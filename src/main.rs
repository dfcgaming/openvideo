#![windows_subsystem = "windows"]
use std::{
    cell::Cell,
    ffi::{c_void, CStr, CString},
    mem::size_of,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::*,
    UI::{
        Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, Shell::*,
        WindowsAndMessaging::*,
    },
};
mod gpu;
mod home;
mod menu;
mod motion;
mod native;
mod runtime;
mod settings;
mod volume;
use menu::popup;
use runtime::*;

type Mp = *mut c_void;

#[repr(C)]
struct Event {
    id: i32,
    error: i32,
    user: u64,
    data: Mp,
}
#[derive(Clone, Copy)]
struct Player {
    m: Mp,
    video: HWND,
    window: HWND,
    native: bool,
    generation: usize,
    restore: RECT,
    full: bool,
    drag: bool,
    failed: bool,
    hidden: bool,
    ticks: u32,
    mini: bool,
    shuffle: bool,
    pending: Option<i32>,
    hover: u32,
    active: bool,
    paused: bool,
    muted: bool,
    volume: i32,
    volume_popup: HWND,
    eof: bool,
    waiting: bool,
    motion: motion::Motion,
    position: f64,
    duration: f64,
    speed: f64,
}
thread_local! {
    static STATE: Cell<Player> = const { Cell::new(unsafe { std::mem::zeroed() }) };
}
fn state() -> Player {
    STATE.get()
}
fn update(f: impl FnOnce(&mut Player)) {
    let mut s = state();
    f(&mut s);
    STATE.set(s)
}
fn w(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn c(s: &str) -> CString {
    CString::new(s).unwrap()
}
fn prop(key: &str) -> String {
    unsafe {
        let p = mpv_get_property_string(state().m, c(key).as_ptr());
        if p.is_null() {
            return String::new();
        }
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        mpv_free(p.cast());
        s
    }
}
fn num(k: &str) -> f64 {
    prop(k).parse().unwrap_or_default()
}
fn cmd(args: &[&str]) {
    let strings: Vec<_> = args.iter().map(|s| c(s)).collect();
    let mut a: Vec<_> = strings.iter().map(|s| s.as_ptr()).collect();
    a.push(null());
    unsafe {
        mpv_command_async(state().m, 0, a.as_ptr());
    }
}
const SUBTITLES: &[&str] = &["srt", "ass", "ssa", "vtt"];

fn has_extension(path: &str, extensions: &[&str]) -> bool {
    let ext = path.rsplit('.').next().unwrap_or_default();
    extensions.iter().any(|e| ext.eq_ignore_ascii_case(e))
}

#[test]
fn extension_matching() {
    assert!(has_extension("Film.en.SrT", SUBTITLES));
    assert!(!has_extension("Film.srt.bak", SUBTITLES));
}

fn load(path: &str, append: bool) {
    load_item(path, append, true)
}
fn load_item(path: &str, append: bool, single: bool) {
    if has_extension(path, SUBTITLES) {
        if state().native {
            native::subtitle(path);
            return;
        }
        cmd(&["sub-add", path, "select"]);
        return;
    }
    if state().native {
        native::stop(append);
    }
    if !append {
        native::clear_pending();
    }
    if single && !append && native::try_open(path) {
        return;
    }
    update(|s| s.failed = false);
    cmd(&[
        "loadfile",
        path,
        if append { "append-play" } else { "replace" },
    ]);
    if !append {
        cmd(&["set", "pause", "no"])
    }
}
unsafe fn browse(h: HWND, append: bool, subtitles: bool) {
    let mut b = vec![0u16; 32768];
    let mut o: OPENFILENAMEW = std::mem::zeroed();
    o.lStructSize = size_of::<OPENFILENAMEW>() as u32;
    o.hwndOwner = h;
    o.lpstrFile = b.as_mut_ptr();
    o.nMaxFile = b.len() as u32;
    o.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER | OFN_ALLOWMULTISELECT;
    let filter = w("Media and subtitles\0\
        *.mp4;*.mkv;*.3gp;*.3g2;*.asf;*.divx;*.m2ts;*.mts;*.m2v;\
        *.ogv;*.vob;*.f4v;*.mxf;*.rmvb;*.m3u;*.m3u8;*.pls;\
        *.opus;*.aac;*.wma;*.ac3;*.dts;*.aiff;*.alac;*.ape;*.mka;\
        *.ssa;*.webm;*.mov;*.avi;*.wmv;*.m4v;*.ts;*.mpg;*.mpeg;*.flv;*.wav;*.mp3;\
        *.flac;*.ogg;*.m4a;*.srt;*.vtt;*.ass\0All files\0*.*\0");
    let sub_filter = w("Subtitles\0*.srt;*.vtt;*.ass;*.ssa\0");
    o.lpstrFilter = if subtitles {
        sub_filter.as_ptr()
    } else {
        filter.as_ptr()
    };
    if GetOpenFileNameW(&mut o) != 0 {
        let paths: Vec<_> = b
            .split(|x| *x == 0)
            .take_while(|x| !x.is_empty())
            .map(String::from_utf16_lossy)
            .collect();
        if paths.len() == 1 {
            load(&paths[0], append)
        } else {
            for (i, name) in paths.iter().skip(1).enumerate() {
                load_item(&format!("{}\\{}", paths[0], name), append || i > 0, false)
            }
        }
    }
}
fn clock(t: f64) -> String {
    let t = t as u64;
    if t >= 3600 {
        format!("{}:{:02}:{:02}", t / 3600, t / 60 % 60, t % 60)
    } else {
        format!("{:02}:{:02}", t / 60, t % 60)
    }
}
unsafe fn size(h: HWND) -> (i32, i32) {
    let mut r = std::mem::zeroed::<RECT>();
    GetClientRect(h, &mut r);
    (r.right, r.bottom)
}
unsafe fn layout(h: HWND) {
    let (x, y) = size(h);
    let s = state();
    if s.video.is_null() {
        return;
    }
    if s.native {
        native::resize(x, y - if s.hidden { 0 } else { 104 });
    }
    MoveWindow(
        s.video,
        0,
        0,
        x,
        (y - if s.hidden { 0 } else { 104 }).max(1),
        1,
    );
    InvalidateRect(h, null(), 0);
}
unsafe fn fullscreen(h: HWND) {
    if state().mini {
        mini(h)
    }
    let s = state();
    let mut r = s.restore;
    if !s.full {
        GetWindowRect(h, &mut r);
        update(|s| {
            s.restore = r;
            s.full = true
        });
        let mut info = std::mem::zeroed::<MONITORINFO>();
        info.cbSize = size_of::<MONITORINFO>() as u32;
        GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info);
        r = info.rcMonitor;
    } else {
        update(|s| {
            s.full = false;
            s.hidden = false
        })
    }
    SetWindowLongPtrW(
        h,
        GWL_STYLE,
        (WS_VISIBLE
            | WS_CLIPCHILDREN
            | if s.full {
                WS_OVERLAPPEDWINDOW
            } else {
                WS_POPUP
            }) as isize,
    );
    SetWindowPos(
        h,
        null_mut(),
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        SWP_FRAMECHANGED | SWP_NOZORDER,
    );
    layout(h)
}
unsafe fn fill(d: HDC, x: i32, y: i32, width: i32, height: i32, color: u32) {
    let b = CreateSolidBrush(color);
    FillRect(
        d,
        &RECT {
            left: x,
            top: y,
            right: x + width,
            bottom: y + height,
        },
        b,
    );
    DeleteObject(b);
}
unsafe fn label(d: HDC, s: &str, x: i32, y: i32, width: i32, font: i32, color: u32) {
    text_at(d, s, (x, y, x + width), font, color, DT_CENTER)
}
unsafe fn text_at(
    d: HDC,
    s: &str,
    (x, y, right): (i32, i32, i32),
    font: i32,
    color: u32,
    align: u32,
) {
    let key = (font, s.starts_with('\u{e000}'));
    let f = FONTS.with(|fonts| {
        *fonts.borrow_mut().entry(key).or_insert_with(|| {
            CreateFontW(
                -font,
                0,
                0,
                0,
                500,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w(if key.1 {
                    "Segoe Fluent Icons"
                } else {
                    "Segoe UI"
                })
                .as_ptr(),
            )
        })
    });
    let old = SelectObject(d, f);
    SetTextColor(d, color);
    SetBkMode(d, 1);
    DrawTextW(
        d,
        w(s.trim_start_matches('\u{e000}')).as_ptr(),
        -1,
        &mut RECT {
            left: x,
            top: y - 24,
            right,
            bottom: y + 24,
        },
        align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
    );
    SelectObject(d, old);
}
thread_local! {
    static FONTS: std::cell::RefCell<std::collections::HashMap<(i32, bool), HFONT>> = Default::default();
}
const MUTED: u32 = 0x646464;
const INK: u32 = 0x242424;
const BLUE: u32 = 0xb76700;
const MPV_WAKE: u32 = WM_APP + 1;
// libmpv calls from a worker thread. Only the UI thread touches Player.
unsafe extern "C" fn wake(ctx: Mp) {
    PostMessageW(ctx.cast(), MPV_WAKE, 0, 0);
}
unsafe fn mini(h: HWND) {
    if state().full {
        fullscreen(h)
    }
    let s = state();
    let mut r = s.restore;
    if !s.mini {
        GetWindowRect(h, &mut r);
        update(|s| {
            s.restore = r;
            s.mini = true
        });
        r.left = r.right - 480;
        r.top = r.bottom - 400;
    } else {
        update(|s| s.mini = false)
    }
    SetWindowPos(
        h,
        if s.mini { HWND_NOTOPMOST } else { HWND_TOPMOST },
        r.left,
        r.top,
        r.right - r.left,
        r.bottom - r.top,
        0,
    );
    layout(h)
}
fn buttons(x: i32) -> Vec<(i32, i32, u32)> {
    let m = x / 2;
    let mut b = vec![
        (m - 26, 52, 5),
        (m - 74, 42, 4),
        (m + 32, 42, 6),
        (x - 46, 40, 9),
        (x - 88, 40, 20),
    ];
    if x < 680 {
        b.extend([(6, 40, 1), (50, 40, 8)]);
        return b;
    }
    b.extend([
        (m - 118, 40, 3),
        (m + 78, 40, 7),
        (m - 162, 40, 18),
        (m + 122, 40, 17),
        (8, 64, 1),
        (76, 54, 2),
        (x - 130, 40, 10),
        (x - 174, 42, 8),
    ]);
    if x >= 850 {
        b.push((x - 260, 40, 67));
    }
    if x >= 770 {
        b.push((x - 218, 42, 19));
        b.push((136, 44, 21));
    }
    b
}
fn repeat_mode() -> u8 {
    if prop("loop-file") == "inf" {
        1
    } else if prop("loop-playlist") == "inf" {
        2
    } else {
        0
    }
}
unsafe fn tracks(h: HWND) {
    let mut items = vec![
        (12, "Add subtitle…".into(), false),
        (22, "Subtitles off".into(), prop("sid") == "no"),
    ];
    for i in 0..num("track-list/count") as usize {
        let get = |key: &str| prop(&format!("track-list/{i}/{key}"));
        let kind = get("type");
        if kind != "sub" && kind != "audio" {
            continue;
        }
        let id = get("id");
        items.push((
            10000 + i as u32,
            format!(
                "{} {}   {} {}  ({})",
                if kind == "sub" { "CC" } else { "Audio" },
                id,
                get("lang"),
                get("title"),
                get("codec")
            ),
            get("selected") == "yes",
        ));
    }
    popup(h, items)
}
const SPEEDS: [&str; 10] = [
    "0.25", "0.5", "0.75", "1", "1.25", "1.5", "1.75", "2", "3", "4",
];

const MAX_VOLUME: i32 = 125;
fn volume_limit(native: bool) -> i32 {
    if native {
        100
    } else {
        MAX_VOLUME
    }
}
fn speaker(s: Player) -> &'static str {
    if s.muted || s.volume == 0 {
        "\u{e000}\u{e74f}"
    } else {
        "\u{e000}\u{e767}"
    }
}

unsafe fn slider(d: HDC, left: i32, y: i32, width: i32, pos: i32, color: u32) {
    fill(d, left, y - 2, width, 4, 0xd4d4d4);
    fill(d, left, y - 2, pos, 4, color);
    draw_knob(d, left + pos, y, color);
}
unsafe fn draw_knob(d: HDC, x: i32, y: i32, color: u32) {
    let knob = CreateSolidBrush(color);
    let old = SelectObject(d, knob);
    let pen = SelectObject(d, GetStockObject(NULL_PEN));
    Ellipse(d, x - 7, y - 7, x + 7, y + 7);
    SelectObject(d, old);
    SelectObject(d, pen);
    DeleteObject(knob);
}

unsafe fn set_volume(h: HWND, level: i32, muted: bool) {
    let s = state();
    let level = level.clamp(0, volume_limit(s.native));
    if s.volume == level && s.muted == muted {
        return;
    }
    if s.native {
        native::set_volume(level, muted);
    }
    if s.volume != level {
        cmd(&["set", "volume", &level.to_string()]);
    }
    if s.muted != muted {
        cmd(&["set", "mute", if muted { "yes" } else { "no" }]);
    }
    update(|s| {
        s.volume = level;
        s.muted = muted;
    });
    if !s.volume_popup.is_null() {
        InvalidateRect(s.volume_popup, null(), 0);
    }
    if s.muted != muted || (level == 0) != (s.volume == 0) {
        InvalidateRect(h, null(), 0);
    }
}

unsafe fn paint(h: HWND) {
    let mut ps = std::mem::zeroed::<PAINTSTRUCT>();
    let out = BeginPaint(h, &mut ps);
    let (x, y) = size(h);
    if x <= 0 || y <= 0 || state().hidden {
        EndPaint(h, &ps);
        return;
    }
    let idle = IsWindowVisible(state().video) == 0;
    let timeline_only = !idle && ps.rcPaint.top >= y - 104 && ps.rcPaint.bottom <= y - 62;
    let height = if idle { y } else { 104 };
    let knob_only = timeline_only && ps.rcPaint.left >= 83 && ps.rcPaint.right <= x - 83;
    let left = if knob_only { ps.rcPaint.left } else { 0 };
    let width = if knob_only {
        ps.rcPaint.right - left
    } else {
        x
    };
    let d = CreateCompatibleDC(out);
    let buffer_height = if timeline_only { 42 } else { height };
    let bmp = CreateCompatibleBitmap(out, width, buffer_height);
    if knob_only {
        SetViewportOrgEx(d, -left, 0, null_mut());
    }
    let prev = SelectObject(d, bmp);
    let top = height - 104;
    if idle {
        fill(d, 0, 0, x, top, 0xf8f8f8);
        home::draw(d, x, top);
    }
    fill(d, 0, top, x, 104, 0xf3f3f3);
    fill(d, 0, top, x, 1, 0xe2e2e2);
    let s = state();
    let t = s.motion.shown;
    let len = s.duration;
    let (_, pos) = timeline(t, len, x);
    if !knob_only {
        label(d, &clock(t), 0, top + 22, 90, 14, INK);
        label(d, &clock(len), x - 90, top + 22, 90, 14, INK);
    }
    slider(d, 90, top + 22, x - 180, pos, BLUE);
    if !timeline_only {
        let paused = s.paused || idle || s.eof;
        let speed = format!("{}×", s.speed);
        let repeat = repeat_mode();
        let icon = |id| match id {
            1 => "Open",
            2 => speed.as_str(),
            3 => "\u{e000}\u{e892}",
            4 => "−10",
            5 => {
                if paused {
                    "\u{e000}\u{e768}"
                } else {
                    "\u{e000}\u{e769}"
                }
            }
            6 => "+30",
            7 => "\u{e000}\u{e893}",
            8 => speaker(s),
            67 => "\u{e000}\u{e713}",
            9 => "•••",
            10 => {
                if state().full {
                    "\u{e000}\u{e73f}"
                } else {
                    "\u{e000}\u{e740}"
                }
            }
            17 => {
                if repeat == 1 {
                    "\u{e000}\u{e8ed}"
                } else {
                    "\u{e000}\u{e8ee}"
                }
            }
            18 => "\u{e000}\u{e8b1}",
            19 => "CC",
            20 => "\u{e000}\u{ee49}",
            21 => "\u{e000}\u{e8fd}",
            _ => "",
        };
        let mut pt = std::mem::zeroed::<POINT>();
        GetCursorPos(&mut pt);
        ScreenToClient(h, &mut pt);
        for (left, width, id) in buttons(x) {
            let hover = pt.x >= left && pt.x < left + width && pt.y >= y - 62;
            if id == 5 || hover || id == 1 {
                let b = CreateSolidBrush(if id == 5 {
                    BLUE
                } else {
                    if hover {
                        0xe5e5e5
                    } else {
                        0xfefefe
                    }
                });
                let old = SelectObject(d, b);
                let pen = SelectObject(d, GetStockObject(NULL_PEN));
                RoundRect(d, left, top + 48, left + width, top + 88, 12, 12);
                SelectObject(d, old);
                SelectObject(d, pen);
                DeleteObject(b);
            }
            label(
                d,
                icon(id),
                left,
                top + 68,
                width,
                if id == 5 { 20 } else { 15 },
                if id == 5 {
                    0xffffff
                } else if (id == 17 && repeat != 0)
                    || (id == 18 && state().shuffle)
                    || (id == 20 && state().mini)
                {
                    BLUE
                } else {
                    INK
                },
            );
        }
    }
    BitBlt(
        out,
        left,
        y - height,
        width,
        buffer_height,
        d,
        left,
        0,
        SRCCOPY,
    );
    SelectObject(d, prev);
    DeleteObject(bmp);
    DeleteDC(d);
    EndPaint(h, &ps);
}
unsafe fn media_info(h: HWND, info: &str) {
    MessageBoxW(h, w(info).as_ptr(), w("Media information").as_ptr(), MB_OK);
}

unsafe fn action(h: HWND, id: u32) {
    if state().native && native::handle(h, id) {
        return;
    }
    if id == 70 {
        native::toggle(h);
        return;
    }
    match id {
        1 => browse(h, false, false),
        2 => {
            let speed = num("speed").to_string();
            popup(
                h,
                SPEEDS
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (40 + i as u32, format!("{v}×"), speed == *v))
                    .collect(),
            )
        }
        40..=49 => cmd(&["set", "speed", SPEEDS[id as usize - 40]]),
        3 => cmd(&["playlist-prev", "weak"]),
        4 => cmd(&["seek", "-10", "relative+exact"]),
        5 => {
            if prop("idle-active") == "yes" {
                browse(h, false, false)
            } else if prop("eof-reached") == "yes" {
                cmd(&["seek", "0", "absolute"]);
                cmd(&["set", "pause", "no"])
            } else {
                cmd(&["cycle", "pause"])
            }
        }
        6 => cmd(&["seek", "30", "relative+exact"]),
        7 => cmd(&["playlist-next", "weak"]),
        8 => set_volume(h, state().volume, !state().muted),
        67 => settings::menu(h),
        68 => settings::choose(h),
        9 => menu::main_menu(h),
        31 => menu::settings(h),
        39 => gpu::choose(h),
        61 => gpu::Decode::Auto.select(),
        62 => gpu::Decode::Direct.select(),
        63 => gpu::Decode::Cpu.select(),
        64..=66 | 69 => gpu::save_renderer(h, id),
        32..=38 | 100..=219 => menu::adjust(h, id),
        10 => fullscreen(h),
        11 => browse(h, true, false),
        12 => browse(h, false, true),
        13 => cmd(&["cycle", "sid"]),
        14 => cmd(&["cycle", "aid"]),
        15 | 16 => set_volume(h, state().volume + if id == 15 { 5 } else { -5 }, false),
        17 => {
            let r = repeat_mode();
            cmd(&["set", "loop-playlist", if r == 0 { "inf" } else { "no" }]);
            cmd(&["set", "loop-file", if r == 2 { "inf" } else { "no" }]);
        }
        18 => {
            cmd(&[if state().shuffle {
                "playlist-unshuffle"
            } else {
                "playlist-shuffle"
            }]);
            update(|s| s.shuffle = !s.shuffle);
            InvalidateRect(h, null(), 0);
        }
        19 => tracks(h),
        20 => mini(h),
        21 => queue(h, num("playlist-pos") as usize / 30 * 30),
        29 => cmd(&["playlist-clear"]),
        30 => volume::toggle(h),
        1000000.. => queue(h, (id - 1000000) as usize),
        22 => cmd(&["set", "sid", "no"]),
        23 => cmd(&["frame-step"]),
        24 => cmd(&["frame-back-step"]),
        25 => cmd(&["cycle-values", "panscan", "1", "0"]),
        26 => cmd(&["cycle-values", "video-rotate", "90", "180", "270", "0"]),
        27 => {
            let info = [
                "filename",
                "file-format",
                "video-codec",
                "width",
                "height",
                "container-fps",
                "gpu-api",
                "hwdec-current",
                "hwdec-interop",
                "current-vo",
                "video-params/pixelformat",
                "d3d11va-zero-copy",
                "frame-drop-count",
                "decoder-frame-drop-count",
                "audio-codec",
                "audio-params/samplerate",
            ]
            .map(|k| format!("{k}    {}", prop(k)))
            .join("\n");
            media_info(h, &info);
        }
        28 => cmd(&["stop"]),
        10000..=99999 => {
            let key = format!("track-list/{}", id - 10000);
            cmd(&[
                "set",
                if prop(&format!("{key}/type")) == "sub" {
                    "sid"
                } else {
                    "aid"
                },
                &prop(&format!("{key}/id")),
            ])
        }
        100000..=999999 => cmd(&["playlist-play-index", &(id - 100000).to_string()]),
        _ => (),
    }
}
unsafe fn seek(x: i32, width: i32, exact: bool) {
    if state().native {
        if exact {
            native::seek_time(motion::fraction(x, width) * state().duration);
        }
        return;
    }
    let p = motion::fraction(x, width) * 100.;
    cmd(&[
        "seek",
        &p.to_string(),
        if exact {
            "absolute-percent+exact"
        } else {
            "absolute-percent+keyframes"
        },
    ])
}
#[repr(C)]
struct Property {
    name: *const i8,
    format: i32,
    data: Mp,
}
const FLAG: i32 = 3;
const DOUBLE: i32 = 5;
const POSITION: u64 = 100;

// Only read the property while libmpv owns the current event.
unsafe fn observed(e: &Event) {
    if e.data.is_null() {
        return;
    }
    let p = &*e.data.cast::<Property>();
    let flag = p.format == FLAG && !p.data.is_null() && *p.data.cast::<i32>() != 0;
    let number = if p.format == DOUBLE && !p.data.is_null() {
        *p.data.cast::<f64>()
    } else {
        0.
    };
    update(|s| match e.user {
        1 => s.active = p.format == FLAG && !flag,
        2 => s.paused = flag,
        3 => s.muted = flag,
        4 => s.speed = if number > 0. { number } else { 1. },
        5 => s.eof = flag,
        6 => s.duration = number,
        POSITION => s.position = number,
        _ => (),
    });
}

fn timeline(t: f64, len: f64, width: i32) -> (u64, i32) {
    let ratio = if len > 0. {
        (t / len).clamp(0., 1.)
    } else {
        0.
    };
    (t as u64, ((width - 180).max(0) as f64 * ratio) as i32)
}

unsafe fn request_position() {
    if state().native {
        native::sample(state().window);
        return;
    }
    let s = state();
    if s.active
        && !s.waiting
        && mpv_get_property_async(s.m, POSITION, c"time-pos".as_ptr(), DOUBLE) >= 0
    {
        update(|s| s.waiting = true);
    }
}
unsafe fn tick(h: HWND, timer: bool) {
    let before = state();
    if before.native && !timer {
        // Drain notifications from the idle engine without overwriting Windows playback state.
        while (*mpv_wait_event(before.m, 0.)).id != 0 {}
        return;
    }
    let mut changed = false;
    let mut reply = false;
    if !before.native {
        loop {
            let e = &*mpv_wait_event(before.m, 0.);
            match e.id {
                0 => break,
                3 if e.user == POSITION => {
                    update(|s| s.waiting = false);
                    if e.error >= 0 {
                        observed(e);
                        reply = true;
                    }
                }
                22 => {
                    observed(e);
                    changed = true;
                }
                7 => {
                    let failed = !e.data.is_null() && *e.data.cast::<i32>() == 4;
                    update(|s| {
                        s.failed = failed;
                        if failed {
                            native::clear_pending();
                        }
                        s.position = 0.;
                        s.motion.reset();
                    });
                    changed = true;
                }
                8 => {
                    update(|s| {
                        s.failed = false;
                        s.position = 0.;
                        s.motion.reset();
                    });
                    SetWindowTextW(
                        h,
                        w(&format!("{}  —  OpenVideo", prop("filename"))).as_ptr(),
                    );
                    native::loaded(h);
                    changed = true;
                }
                18 | 20 | 21 => changed = true,
                _ => (),
            }
        }
    }
    let s = state();
    if reply {
        motion::frame(h, true);
    }
    if !changed && !timer {
        return;
    }
    let playing = s.active && !s.paused && !s.eof;
    if changed && s.active != (IsWindowVisible(s.video) != 0) {
        ShowWindow(s.video, if s.active { SW_SHOWNA } else { SW_HIDE });
        if !s.active {
            SetWindowTextW(h, w("OpenVideo").as_ptr());
        }
    }
    if timer {
        if let Some(x) = s.pending {
            seek(x, size(h).0, false);
            update(|s| s.pending = None)
        }
    }
    if s.full && playing && !s.drag && s.volume_popup.is_null() && timer {
        update(|s| s.ticks = s.ticks.saturating_add(1))
    } else if !playing || !s.full || s.drag || !s.volume_popup.is_null() {
        update(|s| s.ticks = 0)
    }
    let hidden = state().ticks > 22;
    if hidden != s.hidden {
        update(|s| s.hidden = hidden);
        layout(h)
    }
    if changed || hidden != s.hidden {
        motion::refresh_timer(h);
    }
    if !hidden && IsIconic(h) == 0 {
        request_position();
        if changed {
            InvalidateRect(h, null(), 0);
        }
    }
}
unsafe fn reveal_controls(h: HWND) {
    let hidden = state().hidden;
    update(|s| {
        s.ticks = 0;
        s.hidden = false;
    });
    if hidden {
        layout(h);
        motion::refresh_timer(h);
        request_position();
    }
}
unsafe extern "system" fn window(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let s = state();
    let x = lp as i16 as i32;
    let y = (lp >> 16) as i16 as i32;
    match msg {
        WM_MEASUREITEM if wp == 0 => return menu::measure(lp),
        WM_DRAWITEM if wp == 0 => return menu::draw(lp),
        WM_GETMINMAXINFO => {
            (*(lp as *mut MINMAXINFO)).ptMinTrackSize = if s.mini {
                POINT { x: 390, y: 270 }
            } else {
                POINT { x: 700, y: 386 }
            };
        }
        WM_MOVE | WM_KILLFOCUS => volume::close(),
        WM_SIZE => {
            volume::close();
            layout(h);
            motion::refresh_timer(h);
            if !s.m.is_null() && wp != SIZE_MINIMIZED as usize {
                request_position();
            }
        }
        WM_PAINT if !s.m.is_null() => paint(h),
        WM_ERASEBKGND => return 1,
        WM_TIMER if wp == 2 => {
            KillTimer(h, 2);
            PostQuitMessage(0);
        }
        WM_TIMER if wp == 4 => {
            KillTimer(h, 4);
            request_position();
        }
        WM_TIMER if wp == 3 => motion::frame(h, false),
        WM_TIMER => tick(h, true),
        MPV_WAKE => tick(h, false),
        WM_MOUSEMOVE => {
            let (width, height) = size(h);
            reveal_controls(h);
            let hover = if y < height - 62 {
                if !s.active && y < height - 104 {
                    home::hit(width, height - 104, x, y).map_or(0, |id| 100 + id)
                } else {
                    0
                }
            } else {
                buttons(width)
                    .into_iter()
                    .find(|(l, w, _)| x >= *l && x < l + w && y >= height - 62)
                    .map_or(0, |b| b.2)
            };
            if hover != s.hover {
                update(|s| s.hover = hover);
                InvalidateRect(h, null(), 0);
            }
            if s.drag {
                update(|s| s.pending = Some(x));
                motion::scrub(h, x, width);
            }
        }
        WM_LBUTTONUP => {
            if s.drag {
                motion::scrub(h, x, size(h).0);
                seek(x, size(h).0, true);
                SetTimer(h, 4, 210, None);
                ReleaseCapture();
                update(|s| s.drag = false)
            }
        }
        WM_CAPTURECHANGED => {
            update(|s| {
                s.drag = false;
                s.pending = None
            });
            motion::refresh_timer(h);
            tick(h, true);
        }
        WM_LBUTTONDBLCLK if IsWindowVisible(s.video) != 0 && y < size(h).1 - 104 => {
            action(h, 5);
            fullscreen(h)
        }
        WM_LBUTTONDOWN if !s.volume_popup.is_null() => {
            let (width, height) = size(h);
            if y >= height - 62
                && buttons(width)
                    .iter()
                    .any(|&(l, w, id)| id == 8 && x >= l && x < l + w)
            {
                action(h, 8);
            } else {
                volume::close();
            }
        }
        WM_LBUTTONDOWN => {
            let (width, height) = size(h);
            if IsWindowVisible(s.video) == 0 && y < height - 104 {
                action(h, home::hit(width, height - 104, x, y).unwrap_or(1))
            } else if y < height - 104 || s.hidden {
                action(h, 5)
            } else if y < height - 62 {
                if s.duration > 0. && x >= 80 && x <= width - 80 {
                    SetCapture(h);
                    update(|s| s.drag = true);
                    motion::refresh_timer(h);
                    motion::scrub(h, x, width);

                    seek(x, width, false)
                }
            } else {
                for (left, len, id) in buttons(width) {
                    if x >= left && x < left + len {
                        action(h, if id == 8 { 30 } else { id });
                        break;
                    }
                }
            }
        }
        WM_RBUTTONUP => {
            volume::close();
            action(h, 9)
        }
        WM_MOUSEWHEEL => action(h, if (wp >> 16) as i16 > 0 { 15 } else { 16 }),
        WM_KEYDOWN => {
            reveal_controls(h);
            action(
                h,
                match wp {
                    79 if GetKeyState(17) < 0 => 1,
                    32 | 179 => 5,
                    73 => 20,
                    71 => 31,
                    72 => 39,
                    81 => 21,
                    190 => 23,
                    188 => 24,
                    176 => 7,
                    177 => 3,
                    178 => 28,
                    37 => 4,
                    39 => 6,
                    38 => 15,
                    40 => 16,
                    77 => 8,
                    70 | 122 => 10,
                    27 if !s.volume_popup.is_null() => 30,
                    27 if s.full => 10,
                    83 => 13,
                    65 => 14,
                    78 => 7,
                    80 => 3,
                    _ => 0,
                },
            )
        }
        WM_DROPFILES => {
            let drop = wp as HDROP;
            let count = DragQueryFileW(drop, u32::MAX, null_mut(), 0);
            for i in 0..count {
                let mut b = vec![0; 32768];
                let n = DragQueryFileW(drop, i, b.as_mut_ptr(), 32768);
                load_item(
                    &String::from_utf16_lossy(&b[..n as usize]),
                    i > 0,
                    count == 1,
                )
            }
            DragFinish(drop);
        }
        native::EVENT => native::event(h, wp, lp),
        WM_CLOSE => {
            KillTimer(h, 1);
            PostQuitMessage(0);
        }
        WM_DESTROY => PostQuitMessage(0),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}
fn main() {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_SYSTEM_AWARE);
        if let Err(e) = runtime::init() {
            MessageBoxW(
                null_mut(),
                w(&e.to_string()).as_ptr(),
                w("OpenVideo setup").as_ptr(),
                MB_ICONERROR,
            );
            return;
        }
        let instance = GetModuleHandleW(null());
        let name = w("OpenVideo");
        const ICON_ID: usize = 1;
        let class = WNDCLASSW {
            style: CS_DBLCLKS,
            hIcon: LoadIconW(instance, ICON_ID as *const u16),
            hInstance: instance,
            lpfnWndProc: Some(window),
            lpszClassName: name.as_ptr(),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            ..std::mem::zeroed()
        };
        RegisterClassW(&class);
        volume::register(instance);
        let h = CreateWindowExW(
            WS_EX_ACCEPTFILES,
            name.as_ptr(),
            name.as_ptr(),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1050,
            680,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        let dark = 0i32;
        windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute(
            h,
            20,
            (&dark as *const i32).cast(),
            4,
        );
        let video = CreateWindowExW(
            0,
            w("STATIC").as_ptr(),
            null(),
            WS_CHILD | WS_DISABLED | WS_CLIPCHILDREN | 4,
            0,
            0,
            1,
            1,
            h,
            null_mut(),
            instance,
            null(),
        );
        let m = mpv_create();
        if m.is_null() || h.is_null() || video.is_null() {
            MessageBoxW(
                h,
                w("Could not create player").as_ptr(),
                name.as_ptr(),
                MB_ICONERROR,
            );
            return;
        }
        let renderer = gpu::Renderer::startup();
        for (k, v) in [
            ("gpu-api", renderer.api()),
            ("vo", renderer.output()),
            ("wid", &*(video as usize).to_string()),
            ("keep-open", "yes"),
            ("idle", "yes"),
            ("force-window", "yes"),
            ("volume-max", &MAX_VOLUME.to_string()),
            ("volume", "100"),
            ("input-default-bindings", "no"),
            ("osc", "no"),
            ("load-scripts", "no"),
            ("ytdl", "no"),
            ("audio-display", "no"),
        ]
        .into_iter()
        .chain(gpu::Decode::from_env().options())
        {
            if mpv_set_option_string(m, c(k).as_ptr(), c(v).as_ptr()) < 0 {
                MessageBoxW(h, w(k).as_ptr(), name.as_ptr(), MB_ICONERROR);
                return;
            }
        }
        if mpv_initialize(m) < 0 {
            MessageBoxW(
                h,
                w("Could not initialize libmpv").as_ptr(),
                name.as_ptr(),
                MB_ICONERROR,
            );
            return;
        }
        STATE.set(Player {
            m,
            video,
            window: h,
            volume: 100,
            speed: 1.,
            ..std::mem::zeroed()
        });
        for (id, key, format) in [
            (1, "idle-active", FLAG),
            (2, "pause", FLAG),
            (3, "mute", FLAG),
            (4, "speed", DOUBLE),
            (5, "eof-reached", FLAG),
            (6, "duration", DOUBLE),
            (7, "loop-file", 0),
            (8, "loop-playlist", 0),
        ] {
            mpv_observe_property(m, id, c(key).as_ptr(), format);
        }
        mpv_set_wakeup_callback(m, wake, h.cast());
        layout(h);
        ShowWindow(h, SW_SHOW);
        settings::first_launch(h);
        for (i, path) in std::env::args().skip(1).enumerate() {
            load_item(&path, i > 0, std::env::args_os().len() == 2)
        }
        // Keep timed benchmark windows independent of foreground focus.
        if std::env::var_os("OPENVIDEO_STATS").is_some() {
            if let Some(secs) = std::env::var("OPENVIDEO_BENCH_SECONDS")
                .ok()
                .and_then(|v| v.parse::<u32>().ok())
                .filter(|v| (1..=30).contains(v))
            {
                SetTimer(h, 2, (secs + 6) * 1000, None);
            }
        }
        let mut msg = std::mem::zeroed::<MSG>();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        gpu::write_stats();
        if state().native {
            native::stop(false);
        }
        mpv_terminate_destroy(m);
        DestroyWindow(h);
        FONTS.with(|fonts| {
            for (_, f) in fonts.borrow_mut().drain() {
                DeleteObject(f);
            }
        });
    }
}
#[test]
fn time_display() {
    assert_eq!(clock(59.9), "00:59");
    assert_eq!(clock(3600.), "1:00:00");
}

unsafe fn queue(h: HWND, start: usize) {
    let n = num("playlist-count") as usize;
    let current = num("playlist-pos") as usize;
    let mut items = vec![
        (11, format!("Add to queue…   ({n} files)"), false),
        (29, "Clear other items".into(), false),
    ];
    let start = start.min(n.saturating_sub(1) / 30 * 30);
    if start > 0 {
        items.push((1000000 + start as u32 - 30, "Previous page".into(), false))
    }
    for i in start..(start + 30).min(n) {
        let path = prop(&format!("playlist/{i}/filename"));
        let name = path.rsplit(['/', '\\']).next().unwrap_or("");
        items.push((
            100000 + i as u32,
            format!("{}   {}", i + 1, name),
            i == current,
        ))
    }
    if start + 30 < n {
        items.push((1000000 + start as u32 + 30, "Next page".into(), false))
    }
    popup(h, items)
}

#[test]
fn toolbar_fits() {
    for width in 370..1500 {
        let mut b = buttons(width);
        b.sort();
        assert!(
            b.windows(2).all(|p| p[0].0 + p[0].1 <= p[1].0),
            "overlap at {width}"
        );
        assert!(b.iter().all(|(x, w, _)| *x >= 0 && x + w <= width));
    }
}

#[test]
fn timeline_skips_unchanged_pixels() {
    let frames: Vec<_> = (0..100)
        .map(|i| timeline(i as f64 / 10., 7200., 1034))
        .collect();
    let changes = frames.windows(2).filter(|pair| pair[0] != pair[1]).count();
    assert_eq!(changes, 10);
    assert_eq!(timeline(0., 0., 1034), (0, 0));
    assert_eq!(timeline(60., 45., 1034), (60, 854));
    assert_ne!(timeline(0., 45., 1034), timeline(0.1, 45., 1034));
}

#[test]
#[ignore = "requires generated benchmark clip"]
fn playback_events() {
    runtime::init().unwrap();
    unsafe {
        let m = mpv_create();
        assert!(!m.is_null());
        for key in ["ao", "vo"] {
            assert_eq!(
                mpv_set_option_string(m, c(key).as_ptr(), c"null".as_ptr()),
                0
            );
        }
        assert_eq!(mpv_initialize(m), 0);
        STATE.set(Player {
            m,
            ..std::mem::zeroed()
        });
        for (id, key, format) in [
            (1, "idle-active", FLAG),
            (2, "pause", FLAG),
            (6, "duration", DOUBLE),
        ] {
            assert_eq!(mpv_observe_property(m, id, c(key).as_ptr(), format), 0);
        }
        load("target/OpenVideo-Benchmark.mp4", false);
        let start = std::time::Instant::now();
        let mut paused = false;
        while start.elapsed().as_secs() < 8 {
            let e = &*mpv_wait_event(m, 0.1);
            if e.id == 22 || e.id == 3 {
                observed(e);
            }
            if e.id == 3 {
                update(|s| s.waiting = false);
            }
            if state().position > 0.1 && !paused {
                cmd(&["set", "pause", "yes"]);
                paused = true;
            }
            if state().paused && paused {
                break;
            }
            if e.id == 0 || e.id == 21 {
                request_position();
            }
        }
        let s = state();
        mpv_terminate_destroy(m);
        assert!(s.active && s.paused && s.duration > 44. && s.position > 0.1);
    }
}
