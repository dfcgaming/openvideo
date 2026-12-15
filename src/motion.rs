use super::*;
use std::sync::OnceLock;
use std::time::Instant;

pub fn now() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64()
}

pub fn fraction(x: i32, width: i32) -> f64 {
    ((x - 90) as f64 / (width - 180).max(1) as f64).clamp(0., 1.)
}

// Keep the decoder's clock authoritative. Cap prediction if playback stalls.
#[derive(Clone, Copy, Default)]
pub struct Motion {
    anchor: f64,
    sampled: f64,
    pub shown: f64,
    pub interval: u32,
    hold_until: f64,
    synced: bool,
}
impl Motion {
    pub fn reset(&mut self) {
        self.synced = false;
        self.shown = 0.;
        self.hold_until = 0.;
    }
    pub fn scrub(&mut self, target: f64, now: f64) {
        self.shown = target;
        self.synced = false;
        self.hold_until = now + 0.18;
    }
    pub fn sample(&mut self, position: f64, speed: f64, playing: bool, now: f64) {
        if now < self.hold_until {
            return;
        }
        let predicted = self.predict(now, speed);
        let error = position - predicted;
        if !self.synced || !playing || error.abs() > 0.22 * speed.max(1.) {
            self.anchor = position;
            self.shown = position;
        } else {
            // Ease small timestamp corrections without moving backwards.
            self.anchor = predicted + error * 0.25;
        }
        self.sampled = now;
        self.synced = true;
    }
    fn predict(&self, now: f64, speed: f64) -> f64 {
        self.anchor + (now - self.sampled).clamp(0., 0.15) * speed
    }
    pub fn advance(&mut self, now: f64, speed: f64, len: f64) {
        if self.synced && len > 0. {
            self.shown = self.shown.max(self.predict(now, speed)).min(len);
        }
    }
}

fn cadence(width: i32, len: f64, speed: f64) -> u32 {
    if len <= 0. || speed <= 0. {
        return 0;
    }
    let pixels_per_second = (width - 180).max(1) as f64 * speed / len;
    if pixels_per_second <= 8. {
        0
    } else {
        (500. / pixels_per_second).clamp(16., 60.) as u32
    }
}
pub unsafe fn refresh_timer(h: HWND) {
    let s = state();
    let interval = if s.active && !s.paused && !s.eof && !s.drag && !s.hidden && IsIconic(h) == 0 {
        cadence(size(h).0, s.duration, s.speed)
    } else {
        0
    };
    if interval != s.motion.interval {
        if interval == 0 {
            KillTimer(h, 3);
        } else {
            SetTimer(h, 3, interval, None);
        }
        update(|s| s.motion.interval = interval);
    }
}
pub unsafe fn redraw(h: HWND) {
    let (width, height) = size(h);
    let strip = RECT {
        left: 0,
        top: height - 104,
        right: width,
        bottom: height - 62,
    };
    InvalidateRect(h, &strip, 0);
}
pub unsafe fn frame(h: HWND, reply: bool) {
    let s = state();
    if s.drag || s.hidden || IsIconic(h) != 0 {
        return;
    }
    let now = now();
    let playing = s.active && !s.paused && !s.eof;
    let mut m = s.motion;
    if reply {
        m.sample(s.position, s.speed, playing && m.interval != 0, now);
    }
    if playing && m.interval != 0 {
        m.advance(now, s.speed, s.duration);
    }
    update(|s| s.motion = m);
    let width = size(h).0;
    if timeline(s.motion.shown, s.duration, width) != timeline(m.shown, s.duration, width) {
        redraw(h);
    }
}
pub unsafe fn scrub(h: HWND, x: i32, width: i32) {
    let pos = fraction(x, width);
    update(|s| s.motion.scrub(pos * s.duration, now()));
    redraw(h);
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_clip_moves_between_samples() {
        let mut m = Motion::default();
        m.sample(1., 1., true, 0.);
        for i in 1..=6 {
            m.advance(i as f64 * 0.016, 1., 10.);
            assert_eq!(
                timeline(m.shown, 10., 1180).1,
                (100. + i as f64 * 1.6) as i32
            );
        }
        let last = m.shown;
        m.sample(1.08, 1., true, 0.10);
        m.advance(0.11, 1., 10.);
        assert!(m.shown > last);
        m.advance(10., 1., 10.);
        assert!(m.shown < 1.26);
    }
    #[test]
    fn seek_pause_and_speed() {
        let mut m = Motion::default();
        m.sample(10., 2., true, 0.);
        m.advance(0.05, 2., 20.);
        assert_eq!(m.shown, 10.1);
        m.scrub(4., 0.1);
        m.sample(0., 2., true, 0.15);
        assert_eq!(m.shown, 4.);
        m.sample(4.02, 2., false, 0.3);
        assert_eq!(m.shown, 4.02);
        assert_eq!(fraction(0, 1000), 0.);
        assert_eq!(fraction(500, 1000), 0.5);
        assert_eq!(fraction(999, 1000), 1.);
    }
    #[test]
    fn adaptive_frame_rate() {
        assert_eq!(cadence(1034, 7200., 1.), 0);
        assert_eq!(cadence(1034, 10., 1.), 16);
        assert!(cadence(1034, 45., 1.) < 40);
    }
}
