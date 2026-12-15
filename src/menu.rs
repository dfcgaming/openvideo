use super::*;
use std::cell::RefCell;
use windows_sys::Win32::UI::Controls::{DRAWITEMSTRUCT, MEASUREITEMSTRUCT};
type Row = (u32, String, bool);
thread_local! {static ROWS:RefCell<Vec<Row>>=const{RefCell::new(Vec::new())};}
const BASE: u32 = 0xfafafa;
const MUTED: u32 = 0x646464;
pub unsafe fn popup(h: HWND, items: Vec<Row>) {
    let menu = CreatePopupMenu();
    let brush = CreateSolidBrush(BASE);
    let info = MENUINFO {
        cbSize: size_of::<MENUINFO>() as u32,
        fMask: MIM_BACKGROUND | MIM_STYLE,
        dwStyle: MNS_NOCHECK,
        hbrBack: brush,
        ..std::mem::zeroed()
    };
    SetMenuInfo(menu, &info);
    for (index, (id, _, on)) in items.iter().enumerate() {
        let flags = MF_OWNERDRAW
            | if *id == 0 {
                MF_GRAYED
            } else if *on {
                MF_CHECKED
            } else {
                0
            };
        AppendMenuW(menu, flags, *id as usize, (index + 1) as *const u16);
    }
    ROWS.replace(items);
    let mut p = std::mem::zeroed();
    GetCursorPos(&mut p);
    let mut local = p;
    ScreenToClient(h, &mut local);
    let (width, height) = size(h);
    let align = if local.x > width / 2 {
        TPM_RIGHTALIGN
    } else {
        0
    };
    let vertical = if local.y > height / 2 {
        TPM_BOTTOMALIGN
    } else {
        0
    };
    let choice = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_RIGHTBUTTON | align | vertical,
        p.x,
        p.y,
        0,
        h,
        null(),
    );
    DestroyMenu(menu);
    DeleteObject(brush);
    ROWS.take();
    if choice > 0 {
        action(h, choice as u32)
    }
}
pub unsafe fn measure(lp: isize) -> isize {
    let m = &mut *(lp as *mut MEASUREITEMSTRUCT);
    m.itemWidth = 310;
    m.itemHeight = if m.itemID == 0 { 29 } else { 35 };
    1
}
pub unsafe fn draw(lp: isize) -> isize {
    let item = &*(lp as *const DRAWITEMSTRUCT);
    ROWS.with(|rows| {
        let rows = rows.borrow();
        let Some((id, name, on)) = rows.get(item.itemData.wrapping_sub(1)) else {
            return;
        };
        let r = item.rcItem;
        let d = item.hDC;
        let mid = (r.top + r.bottom) / 2;
        fill(d, r.left, r.top, r.right - r.left, r.bottom - r.top, BASE);
        if item.itemState & 1 != 0 && *id != 0 {
            let b = CreateSolidBrush(0xeeeeee);
            let old = SelectObject(d, b);
            let pen = SelectObject(d, GetStockObject(NULL_PEN));
            RoundRect(d, r.left + 4, r.top + 1, r.right - 4, r.bottom - 1, 12, 12);
            SelectObject(d, old);
            SelectObject(d, pen);
            DeleteObject(b);
        }
        let (title, hint) = name.split_once('\t').unwrap_or((name, ""));
        let heading = *id == 0;
        if *on {
            label(d, "\u{e000}\u{e73e}", r.left + 5, mid, 24, 14, BLUE)
        }
        let right = if hint.is_empty() {
            r.right - 12
        } else {
            r.right - 92
        };
        text_at(
            d,
            title,
            if heading { r.left + 14 } else { r.left + 32 },
            mid,
            right,
            if heading { 12 } else { 14 },
            if heading {
                MUTED
            } else if *on {
                BLUE
            } else {
                INK
            },
            DT_LEFT,
        );
        if !hint.is_empty() {
            text_at(d, hint, right, mid, r.right - 15, 13, MUTED, DT_RIGHT)
        }
    });
    1
}
pub unsafe fn main_menu(h: HWND) {
    let s = state();
    let repeat = repeat_mode();
    popup(
        h,
        vec![
            (67, "Settings".into(), false),
            (0, "Media".into(), false),
            (1, "Open file…\tCtrl+O".into(), false),
            (11, "Add to queue…".into(), false),
            (21, "Play queue\tQ".into(), false),
            (0, "Playback".into(), false),
            (31, "Playback settings\tG".into(), false),
            (2, format!("Speed\t{}×", num("speed")), false),
            (19, "Audio and subtitles".into(), false),
            (30, format!("Volume\t{:.0}%", num("volume")), false),
            (18, "Shuffle".into(), s.shuffle),
            (
                17,
                format!("Repeat\t{}", ["Off", "One", "All"][repeat as usize]),
                repeat != 0,
            ),
            (0, "View".into(), false),
            (20, "Mini player\tI".into(), s.mini),
            (10, "Fullscreen\tF".into(), s.full),
            (27, "Media information".into(), false),
            (28, "Stop".into(), false),
        ],
    )
}
pub unsafe fn settings(h: HWND) {
    popup(
        h,
        vec![
            (0, "Timing".into(), false),
            (
                32,
                format!("Audio delay\t{:+.0} ms", num("audio-delay") * 1000.),
                false,
            ),
            (
                33,
                format!("Subtitle delay\t{:+.0} ms", num("sub-delay") * 1000.),
                false,
            ),
            (
                34,
                format!("Subtitle size\t{:.0}%", num("sub-scale") * 100.),
                false,
            ),
            (0, "Picture".into(), false),
            (39, format!("GPU settings\t{}", gpu::active()), false),
            (35, format!("Brightness\t{:+.0}", num("brightness")), false),
            (36, format!("Contrast\t{:+.0}", num("contrast")), false),
            (37, format!("Saturation\t{:+.0}", num("saturation")), false),
            (25, "Fill window".into(), num("panscan") > 0.),
            (26, format!("Rotate 90°\t{}°", prop("video-rotate")), false),
            (0, "Navigation".into(), false),
            (24, "Previous frame\t,".into(), false),
            (23, "Next frame\t.".into(), false),
            (38, "Reset timing and picture".into(), false),
        ],
    )
}
const OPTIONS: [&str; 6] = [
    "audio-delay",
    "sub-delay",
    "sub-scale",
    "brightness",
    "contrast",
    "saturation",
];
fn values(index: usize) -> &'static [f64] {
    match index {
        0 | 1 => &[
            -2., -1., -0.5, -0.25, -0.1, -0.05, 0., 0.05, 0.1, 0.25, 0.5, 1., 2.,
        ],
        2 => &[0.5, 0.75, 0.9, 1., 1.1, 1.25, 1.5, 1.75, 2.],
        _ => &[-50., -30., -20., -10., -5., 0., 5., 10., 20., 30., 50.],
    }
}
pub unsafe fn adjust(h: HWND, id: u32) {
    match id {
        32..=37 => {
            let index = (id - 32) as usize;
            let key = OPTIONS[index];
            let current = num(key);
            let mut items = vec![(0, key.replace('-', " ").to_uppercase(), false)];
            for (i, &v) in values(index).iter().enumerate() {
                let title = match index {
                    0 | 1 => format!("{:+.0} ms", v * 1000.),
                    2 => format!("{:.0}%", v * 100.),
                    _ => format!("{v:+}"),
                };
                items.push((
                    100 + index as u32 * 20 + i as u32,
                    title,
                    (current - v).abs() < 0.001,
                ));
            }
            popup(h, items)
        }
        38 => {
            for k in OPTIONS.into_iter().chain(["panscan", "video-rotate"]) {
                cmd(&["set", k, if k == "sub-scale" { "1" } else { "0" }]);
            }
        }
        100..=219 => {
            let i = (id - 100) as usize;
            if let Some(v) = values(i / 20).get(i % 20) {
                cmd(&["set", OPTIONS[i / 20], &v.to_string()])
            }
        }
        _ => (),
    }
}
