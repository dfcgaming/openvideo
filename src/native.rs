// Windows.Media.Playback presents directly into a compositor visual. The UI
// never maps decoded frames or runs a per-video-frame callback.
use super::*;
use std::{
    cell::{OnceCell, RefCell},
    path::Path,
};
use windows::{
    core::{Interface, Result, HSTRING},
    Foundation::{Numerics::Vector2, Size, TimeSpan, TypedEventHandler, Uri},
    Media::{
        Core::MediaSource,
        Playback::{MediaPlaybackSession, MediaPlaybackState, MediaPlayer, MediaPlayerSurface},
    },
    System::DispatcherQueueController,
    Win32::System::{
        Com::{CoInitializeEx, COINIT_APARTMENTTHREADED},
        WinRT::{
            Composition::ICompositorDesktopInterop, CreateDispatcherQueueController,
            DispatcherQueueOptions, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT,
        },
    },
    UI::Composition::{CompositionStretch, Compositor, Desktop::DesktopWindowTarget, SpriteVisual},
};

pub const EVENT: u32 = WM_APP + 10;
const FAILED: isize = 1;
const ENDED: isize = 2;
const TICKS: f64 = 10_000_000.;
thread_local! {
    static HOST:OnceCell<Host>=const{OnceCell::new()};
    static CURRENT:RefCell<Option<Clip>>=const{RefCell::new(None)};
    static ENABLED:Cell<bool>=Cell::new(preference());
}
struct Host {
    hwnd: HWND,
    visual: SpriteVisual,
    _target: DesktopWindowTarget,
    compositor: Compositor,
    _queue: DispatcherQueueController,
}
struct Clip {
    path: String,
    original: HWND,
    session: MediaPlaybackSession,
    _surface: MediaPlayerSurface,
    player: MediaPlayer,
}
impl Drop for Clip {
    fn drop(&mut self) {
        let _ = self.player.Close();
    }
}

fn preference() -> bool {
    if let Ok(engine) = std::env::var("OPENVIDEO_ENGINE") {
        return engine == "windows";
    }
    settings::read("engine.txt").trim() == "windows"
}
pub fn enabled() -> bool {
    ENABLED.get()
}
pub unsafe fn toggle(h: HWND) {
    let on = !enabled();
    let saved = settings::save("engine.txt", if on { "windows" } else { "mpv" }).is_ok();
    if saved {
        ENABLED.set(on);
    }
    let msg = if !saved {
        "Could not save your playback preference."
    } else if on {
        "Windows playback will be used for the next local MP4 or M4V. \
         Queues, subtitle controls and picture adjustments switch back to libmpv."
    } else {
        "The next file will use libmpv."
    };
    MessageBoxW(
        h,
        w(msg).as_ptr(),
        w("OpenVideo · Playback engine").as_ptr(),
        MB_OK,
    );
}
fn file_url(path: &Path) -> Option<String> {
    let s = path.to_str()?.replace('\\', "/");
    if s.as_bytes().get(1) != Some(&b':') || !s[2..].starts_with('/') {
        return None;
    }
    let mut url = String::from("file:///");
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b"/:.-_~".contains(&b) {
            url.push(b as char)
        } else {
            url.push_str(&format!("%{b:02X}"))
        }
    }
    Some(url)
}
impl Host {
    unsafe fn new(h: HWND) -> Result<Self> {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let queue = CreateDispatcherQueueController(DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        })?;
        let compositor = Compositor::new()?;
        let visual = compositor.CreateSpriteVisual()?;
        let hwnd = CreateWindowExW(
            WS_EX_NOREDIRECTIONBITMAP,
            w("STATIC").as_ptr(),
            null(),
            WS_CHILD | WS_DISABLED | 4,
            0,
            0,
            1,
            1,
            h,
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        if hwnd.is_null() {
            return Err(windows::core::Error::from_win32());
        }
        let target = compositor
            .cast::<ICompositorDesktopInterop>()?
            .CreateDesktopWindowTarget(windows::Win32::Foundation::HWND(hwnd), true)?;
        target.SetRoot(&visual)?;
        Ok(Self {
            hwnd,
            visual,
            _target: target,
            compositor,
            _queue: queue,
        })
    }
    unsafe fn open(&self, h: HWND, path: &str, url: &str, token: usize) -> Result<Clip> {
        let player = MediaPlayer::new()?;
        let session = player.PlaybackSession()?;
        let (x, y) = size(state().video);
        player.SetSurfaceSize(Size {
            Width: x.max(1) as f32,
            Height: y.max(1) as f32,
        })?;
        let surface = player.GetSurface(&self.compositor)?;
        let brush = self
            .compositor
            .CreateSurfaceBrushWithSurface(&surface.CompositionSurface()?)?;
        brush.SetStretch(CompositionStretch::Uniform)?;
        self.visual.SetBrush(&brush)?;
        let owner = h as usize;
        let signal = move |kind| {
            PostMessageW(owner as HWND, EVENT, token, kind);
        };
        player.MediaFailed(&TypedEventHandler::new(move |_, _| {
            signal(FAILED);
            Ok(())
        }))?;
        player.MediaEnded(&TypedEventHandler::new(move |_, _| {
            signal(ENDED);
            Ok(())
        }))?;
        session.PlaybackStateChanged(&TypedEventHandler::new(move |_, _| {
            signal(0);
            Ok(())
        }))?;
        let source = MediaSource::CreateFromUri(&Uri::CreateUri(&HSTRING::from(url))?)?;
        player.SetVolume((num("volume") / 100.).clamp(0., 1.))?;
        player.SetIsMuted(state().muted)?;
        player.SetSource(&source)?;
        player.Play()?;
        Ok(Clip {
            path: path.to_string(),
            original: state().video,
            player,
            session,
            _surface: surface,
        })
    }
}
pub fn try_open(path: &str) -> bool {
    if state().window.is_null()
        || !enabled()
        || state().shuffle
        || repeat_mode() != 0
        || !has_extension(path, &["mp4", "m4v"])
    {
        return false;
    }
    let Ok(abs) = std::path::absolute(path) else {
        return false;
    };
    if !abs.is_file()
        || SUBTITLES
            .iter()
            .any(|ext| abs.with_extension(ext).is_file())
    {
        return false;
    }
    let Some(url) = file_url(&abs) else {
        return false;
    };
    let h = state().window;
    let token = state().generation.wrapping_add(1);
    update(|s| s.generation = token);
    unsafe {
        let result = HOST.with(|cell| -> Result<_> {
            if cell.get().is_none() {
                let _ = cell.set(Host::new(h)?);
            }
            let host = cell.get().unwrap();
            Ok((host.open(h, path, &url, token)?, host.hwnd))
        });
        let Ok((clip, video)) = result else {
            return false;
        };
        if state().active {
            cmd(&["stop"])
        }
        ShowWindow(state().video, SW_HIDE);
        CURRENT.replace(Some(clip));
        update(|s| {
            s.waiting = false;
            s.native = true;
            s.video = video;
            s.active = true;
            s.paused = false;
            s.eof = false;
            s.duration = 0.;
            s.position = 0.;
            s.motion.reset();
            s.failed = false;
            s.speed = num("speed").max(0.1);
        });
        SetWindowTextW(
            h,
            w(&format!(
                "{}  —  OpenVideo · Windows",
                abs.file_name().unwrap_or_default().to_string_lossy()
            ))
            .as_ptr(),
        );
        layout(h);
        ShowWindow(video, SW_SHOWNA);
        motion::refresh_timer(h);
    }
    true
}
pub unsafe fn resize(x: i32, y: i32) {
    let sz = Size {
        Width: x.max(1) as f32,
        Height: y.max(1) as f32,
    };
    HOST.with(|c| {
        if let Some(host) = c.get() {
            let _ = host.visual.SetSize(Vector2 {
                X: sz.Width,
                Y: sz.Height,
            });
        }
    });
    let _ = with(|c| c.player.SetSurfaceSize(sz));
}
fn with<T>(f: impl FnOnce(&Clip) -> Result<T>) -> Option<T> {
    CURRENT.with(|cell| f(cell.try_borrow().ok()?.as_ref()?).ok())
}
enum Pending {
    Control(u32),
    Subtitle(String),
}
thread_local! {static PENDING:Cell<Option<Pending>>=const{Cell::new(None)};}
pub fn clear_pending() {
    PENDING.take();
}
pub fn subtitle(path: &str) {
    PENDING.set(Some(Pending::Subtitle(path.into())));
    stop(true);
}
pub unsafe fn loaded(h: HWND) {
    match PENDING.take() {
        Some(Pending::Control(id)) => action(h, id),
        Some(Pending::Subtitle(path)) => cmd(&["sub-add", &path, "select"]),
        None => (),
    }
}
pub fn stop(resume: bool) {
    if resume {
        sample(state().window);
    }
    let Some(c) = CURRENT.take() else { return };
    let s = state();
    unsafe {
        ShowWindow(s.video, SW_HIDE);
    }
    let path = c.path.clone();
    update(|v| {
        v.video = c.original;
        v.native = false;
        v.active = false;
        v.waiting = false;
        v.paused = false;
        v.eof = false;
        v.position = 0.;
        v.duration = 0.;
        v.motion.reset();
        v.hidden = false;
    });
    HOST.with(|cell| {
        if let Some(host) = cell.get() {
            let _ = host
                .visual
                .SetBrush(None::<&windows::UI::Composition::CompositionBrush>);
        }
    });
    drop(c);
    unsafe {
        layout(s.window);
        motion::refresh_timer(s.window);
        SetWindowTextW(s.window, w("OpenVideo").as_ptr());
    }
    if resume {
        cmd(&[
            "loadfile",
            &path,
            "replace",
            "-1",
            &format!("start={:.4}", s.position),
        ]);
        cmd(&["set", "pause", if s.paused { "yes" } else { "no" }]);
    }
}
pub fn seek_time(time: f64) {
    let t = time.clamp(0., state().duration.max(0.));
    let _ = with(|c| {
        c.session.SetPosition(TimeSpan {
            Duration: (t * TICKS) as i64,
        })
    });
    update(|s| {
        s.eof = false;
        s.position = t;
        s.motion.reset();
        s.motion.shown = t;
    });
    unsafe { motion::redraw(state().window) }
}
pub fn sample(h: HWND) {
    if let Some(t) = with(|c| c.session.Position()) {
        update(|s| s.position = t.Duration as f64 / TICKS);
        unsafe {
            motion::frame(h, true);
        }
    }
}
pub unsafe fn event(h: HWND, token: usize, kind: isize) {
    if !state().native || state().generation != token {
        return;
    }
    if kind == FAILED {
        update(|s| s.paused = false);
        stop(true);
        return;
    }
    if let Some((status, duration)) =
        with(|c| Ok((c.session.PlaybackState()?, c.session.NaturalDuration()?)))
    {
        update(|s| {
            s.duration = duration.Duration as f64 / TICKS;
            if kind == ENDED {
                s.eof = true
            }
            s.paused = status != MediaPlaybackState::Playing;
        });
        if status == MediaPlaybackState::Playing && state().speed != 1. {
            let _ = with(|c| c.session.SetPlaybackRate(state().speed));
        }
    }
    sample(h);
    motion::refresh_timer(h);
    InvalidateRect(h, null(), 0);
}
pub unsafe fn handle(h: HWND, id: u32) -> bool {
    let s = state();
    match id {
        4 | 6 => {
            sample(h);
            seek_time(state().position + if id == 4 { -10. } else { 30. })
        }
        5 => {
            if s.eof {
                seek_time(0.);
            }
            let _ = with(|c| {
                if s.eof || s.paused {
                    c.player.Play()
                } else {
                    c.player.Pause()
                }
            });
        }
        8 | 15 | 16 | 50..=60 => {
            let vol = match id {
                15 => num("volume") + 5.,
                16 => num("volume") - 5.,
                8 => num("volume"),
                _ => ((id - 50) * 10) as f64,
            }
            .clamp(0., 100.);
            let muted = id == 8 && !s.muted;
            let _ = with(|c| {
                c.player.SetIsMuted(muted)?;
                c.player.SetVolume(vol / 100.)
            });
            update(|s| s.muted = muted);
            cmd(&["set", "volume", &vol.to_string()]);
            cmd(&["set", "mute", if muted { "yes" } else { "no" }]);
        }
        40..=49 => {
            let rate = SPEEDS[id as usize - 40];
            let speed = rate.parse().unwrap();
            if with(|c| c.session.SetPlaybackRate(speed)).is_some() {
                update(|s| s.speed = speed);
                cmd(&["set", "speed", rate]);
            } else {
                stop(true);
                return false;
            }
        }
        27 => {
            let info = with(|c| {
                Ok(format!(
                    "Windows Media Foundation\n{} × {}\n{}",
                    c.session.NaturalVideoWidth()?,
                    c.session.NaturalVideoHeight()?,
                    c.path
                ))
            })
            .unwrap_or_default();
            media_info(h, &info);
        }
        28 => stop(false),
        13 | 14 | 17..=19 | 21..=26 | 29 | 32..=38 | 61..=63 | 100..=219 => {
            PENDING.set(Some(Pending::Control(id)));
            stop(true);
            return true;
        }

        _ => return false,
    }
    motion::refresh_timer(h);
    InvalidateRect(h, null(), 0);
    true
}
#[test]
fn encode_file_path() {
    assert_eq!(
        file_url(Path::new(r"C:\A & B\é#%.mp4")).unwrap(),
        "file:///C:/A%20%26%20B/%C3%A9%23%25.mp4"
    );
}
pub fn write_stats(f: &mut std::fs::File) {
    use std::io::Write;
    let _ = with(|c| {
        let _ = writeln!(
            f,
            "current-vo=Windows.Media.Playback\ntime-pos={}\nwidth={}\nheight={}\nplaying={}\nvolume={}",
            c.session.Position()?.Duration as f64 / TICKS,
            c.session.NaturalVideoWidth()?,
            c.session.NaturalVideoHeight()?,
            c.session.PlaybackState()? == MediaPlaybackState::Playing,
            c.player.Volume()?
        );
        Ok(())
    });
}
