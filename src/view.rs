//! Screen layout: the world is 720 units tall and 960..1600 wide; this maps it onto any window
//! (phone portrait or landscape, desktop, ultrawide) with letterbox bars where needed.
use crate::config::*;
use crate::v2::V2;

#[derive(Copy, Clone, Debug)]
pub struct View {
    pub vw: f32,
    pub scale: f32,
    pub ox: f32,
    pub oy: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn contains(&self, p: V2) -> bool {
        p.x >= self.x && p.x <= self.x + self.w && p.y >= self.y && p.y <= self.y + self.h
    }
}

impl View {
    pub fn compute(screen_w: f32, screen_h: f32) -> View {
        let sw = screen_w.max(1.0);
        let sh = screen_h.max(1.0);
        let vw = (VIEW_H * sw / sh).clamp(VIEW_MIN_W, VIEW_MAX_W);
        let scale = (sw / vw).min(sh / VIEW_H);
        View { vw, scale, ox: (sw - vw * scale) * 0.5, oy: (sh - VIEW_H * scale) * 0.5 }
    }
    /// Window pixels to world units.
    pub fn to_world(&self, px: f32, py: f32) -> V2 {
        V2::new((px - self.ox) / self.scale, (py - self.oy) / self.scale)
    }
    pub fn portrait_hint(&self, screen_w: f32, screen_h: f32) -> bool {
        screen_h > screen_w * 1.05
    }
}

pub fn pause_rect(vw: f32) -> Rect {
    Rect { x: vw - 84.0, y: 16.0, w: 64.0, h: 64.0 }
}
pub fn mute_rect(vw: f32) -> Rect {
    Rect { x: vw - 162.0, y: 16.0, w: 64.0, h: 64.0 }
}
/// Touch: taps to the right of this x drop a gift; the rest of the screen is the drag-to-fly area.
pub fn gift_zone_x(vw: f32) -> f32 {
    vw * 0.68
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wide_desktop_fills_the_window() {
        let v = View::compute(1920.0, 1080.0);
        assert!((v.vw - 1280.0).abs() < 0.5);
        assert!(v.ox.abs() < 0.5 && v.oy.abs() < 0.5);
        assert!((v.scale - 1.5).abs() < 0.01);
    }

    #[test]
    fn phone_landscape_and_portrait_both_fit() {
        for (w, h) in [(2400.0, 1080.0), (1080.0, 2400.0), (800.0, 360.0), (390.0, 844.0), (3440.0, 1440.0)] {
            let v = View::compute(w, h);
            assert!(v.vw >= VIEW_MIN_W && v.vw <= VIEW_MAX_W);
            assert!(v.vw * v.scale <= w + 0.5 && VIEW_H * v.scale <= h + 0.5, "world must fit inside {}x{}", w, h);
            let c = v.to_world(w * 0.5, h * 0.5);
            assert!((c.x - v.vw * 0.5).abs() < 1.0 && (c.y - VIEW_H * 0.5).abs() < 1.0, "centre maps to centre");
        }
    }

    #[test]
    fn buttons_do_not_overlap_each_other() {
        let vw = 1280.0;
        let p = pause_rect(vw);
        let m = mute_rect(vw);
        assert!(m.x + m.w < p.x);
        assert!(p.x + p.w <= vw);
        assert!(gift_zone_x(vw) < p.x);
    }
}
