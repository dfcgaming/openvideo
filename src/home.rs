use super::*;

const LINKS: [(u32, &str, &str); 3] = [
    (1, "\u{e000}\u{e8e5}", "Open video"),
    (11, "\u{e000}\u{e710}", "Add to queue"),
    (31, "\u{e000}\u{e713}", "Playback settings"),
];

fn tiles(width: i32, height: i32) -> impl Iterator<Item = (RECT, u32, &'static str, &'static str)> {
    let span = width - 36;
    LINKS
        .into_iter()
        .enumerate()
        .map(move |(i, (id, icon, name))| {
            let left = 24 + span * i as i32 / 3;
            (
                RECT {
                    left,
                    top: height - 108,
                    right: 12 + span * (i as i32 + 1) / 3,
                    bottom: height - 24,
                },
                id,
                icon,
                name,
            )
        })
}
fn expanded(width: i32, height: i32) -> bool {
    width >= 600 && height >= 340
}
pub fn hit(width: i32, height: i32, x: i32, y: i32) -> Option<u32> {
    if !expanded(width, height) {
        return None;
    }
    if x >= width - 132 && x < width - 24 && (10..46).contains(&y) {
        return Some(67);
    }
    tiles(width, height)
        .find(|(r, ..)| x >= r.left && x < r.right && y >= r.top && y < r.bottom)
        .map(|(_, id, ..)| id)
}
unsafe fn card(d: HDC, r: RECT, hover: bool) {
    let b = CreateSolidBrush(if hover { 0xfff5e9 } else { 0xfdfdfd });
    let border = CreatePen(PS_SOLID, 1, if hover { 0xe7c69e } else { 0xe6e6e6 });
    let old = SelectObject(d, b);
    let pen = SelectObject(d, border);
    RoundRect(d, r.left, r.top, r.right, r.bottom, 15, 15);
    SelectObject(d, old);
    SelectObject(d, pen);
    DeleteObject(b);
    DeleteObject(border);
}
pub unsafe fn draw(d: HDC, width: i32, height: i32) {
    let large = expanded(width, height);
    let (top, bottom) = if large {
        (56, height - 160)
    } else {
        (8, height - 8)
    };
    let mid = (top + bottom) / 2;
    if large {
        card(
            d,
            RECT {
                left: width - 132,
                top: 10,
                right: width - 24,
                bottom: 46,
            },
            state().hover == 167,
        );
        label(d, "\u{e000}\u{e713}", width - 126, 28, 30, 16, BLUE);
        text_at(
            d,
            "Settings",
            (width - 94, 28, width - 26),
            14,
            INK,
            DT_LEFT,
        );
        label(d, "\u{e000}\u{e80f}", 20, 28, 24, 16, BLUE);
        text_at(d, "Home", (50, 28, width - 20), 15, INK, DT_LEFT);
        text_at(
            d,
            "Quick access",
            (24, height - 132, width - 20),
            15,
            INK,
            DT_LEFT,
        );
        for (r, id, icon, name) in tiles(width, height) {
            card(d, r, state().hover == 100 + id);
            label(d, icon, r.left + 12, r.top + 26, 29, 23, BLUE);
            text_at(
                d,
                name,
                (r.left + 16, r.bottom - 22, r.right - 8),
                14,
                INK,
                DT_LEFT,
            );
        }
    }
    card(
        d,
        RECT {
            left: 24,
            top,
            right: width - 24,
            bottom,
        },
        false,
    );
    if bottom - top >= 146 {
        label(d, "\u{e000}\u{e714}", 0, mid - 33, width, 32, BLUE);
    }
    label(
        d,
        if state().failed {
            "Couldn’t open this file"
        } else {
            "OpenVideo"
        },
        0,
        mid + 4,
        width,
        22,
        INK,
    );
    label(
        d,
        "Drop a video here or click to browse",
        0,
        mid + 32,
        width,
        14,
        0x646464,
    );
}

#[test]
fn shortcuts_fit() {
    for w in [600, 680, 1034, 1920] {
        for (r, id, ..) in tiles(w, 400) {
            assert_eq!(hit(w, 400, r.left + 10, r.top + 10), Some(id));
            assert_eq!(hit(w, 400, r.right, r.top + 10), None);
        }
    }
    assert_eq!(hit(480, 240, 100, 150), None);
}
