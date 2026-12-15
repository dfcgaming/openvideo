use super::*;

const WIDTH: i32 = 60;
const TOP: i32 = 32;
const BOTTOM: i32 = TOP + MAX_VOLUME;
const HEIGHT: i32 = BOTTOM + 13;

fn level_at(y: i32, native: bool) -> i32 {
    let span = BOTTOM - TOP;
    ((BOTTOM - y).clamp(0, span) * volume_limit(native) + span / 2) / span
}

pub unsafe fn register(instance: HINSTANCE) {
    RegisterClassW(&WNDCLASSW {
        style: CS_DROPSHADOW,
        hInstance: instance,
        lpfnWndProc: Some(window),
        lpszClassName: w("OpenVideoVolume").as_ptr(),
        hCursor: LoadCursorW(null_mut(), IDC_HAND),
        ..std::mem::zeroed()
    });
}

pub unsafe fn close() {
    let popup = state().volume_popup;
    if !popup.is_null() {
        update(|s| s.volume_popup = null_mut());
        DestroyWindow(popup);
    }
}

pub unsafe fn toggle(h: HWND) {
    if !state().volume_popup.is_null() {
        close();
        return;
    }
    let (width, height) = size(h);
    let Some((left, len, _)) = buttons(width).into_iter().find(|b| b.2 == 8) else {
        return;
    };
    let mut origin = POINT {
        x: left + (len - WIDTH) / 2,
        y: (height - 62 - HEIGHT).max(0),
    };
    ClientToScreen(h, &mut origin);
    let popup = CreateWindowExW(
        WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
        w("OpenVideoVolume").as_ptr(),
        w("Volume").as_ptr(),
        WS_POPUP,
        origin.x,
        origin.y,
        WIDTH,
        HEIGHT,
        h,
        null_mut(),
        GetModuleHandleW(null()),
        null(),
    );
    if popup.is_null() {
        return;
    }
    update(|s| {
        s.volume_popup = popup;
        s.ticks = 0;
    });
    let region = CreateRoundRectRgn(0, 0, WIDTH + 1, HEIGHT + 1, 20, 20);
    if SetWindowRgn(popup, region, 0) == 0 {
        DeleteObject(region);
    }
    ShowWindow(popup, SW_SHOWNOACTIVATE);
}

unsafe fn paint(h: HWND) {
    let s = state();
    let mut ps = std::mem::zeroed();
    let d = BeginPaint(h, &mut ps);
    fill(d, 0, 0, WIDTH, HEIGHT, 0xfafafa);
    let color = if s.muted {
        MUTED
    } else if s.volume > 100 {
        0x1845b4
    } else {
        BLUE
    };
    label(d, &format!("{}%", s.volume), 0, 16, WIDTH, 14, color);
    let x = WIDTH / 2;
    let limit = volume_limit(s.native);
    let position = |v| BOTTOM - ((BOTTOM - TOP) * v + limit / 2) / limit;
    let y = position(s.volume);
    if limit > 100 {
        fill(d, x - 9, position(100), 18, 1, MUTED);
    }
    fill(d, x - 2, TOP, 4, BOTTOM - TOP, 0xd4d4d4);
    fill(d, x - 2, y, 4, BOTTOM - y, color);
    draw_knob(d, x, y, color);
    EndPaint(h, &ps);
}

unsafe extern "system" fn window(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    let s = state();
    let y = (lp >> 16) as i16 as i32;
    let adjust = || set_volume(s.window, level_at(y, s.native), false);
    match msg {
        WM_PAINT => paint(h),
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as isize,
        WM_LBUTTONDOWN if y >= TOP - 9 => {
            SetCapture(h);
            adjust();
        }
        WM_MOUSEMOVE if GetCapture() == h => adjust(),
        WM_LBUTTONUP if GetCapture() == h => {
            adjust();
            ReleaseCapture();
        }
        WM_MOUSEWHEEL => action(s.window, if (wp >> 16) as i16 > 0 { 15 } else { 16 }),
        WM_CLOSE => close(),
        _ => return DefWindowProcW(h, msg, wp, lp),
    }
    0
}

#[test]
fn vertical_volume() {
    assert_eq!(level_at(BOTTOM + 20, false), 0);
    assert_eq!(level_at(BOTTOM - 100, false), 100);
    assert_eq!(level_at(TOP - 20, false), 125);
    assert_eq!(level_at(TOP, true), 100);
    for y in TOP..BOTTOM {
        assert!(level_at(y, false) > level_at(y + 1, false));
    }
}
