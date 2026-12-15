//! Squash-and-stretch bounce for flat sprites, in the spirit of the AllThingsJiggle presets:
//! a damped spring with a stiffness and a damping per second, plus a gentle idle bob so
//! art feels alive without any frame animation.
//!
//! Usage: keep one `Jiggle` per sprite, call `kick` on events (hit, land, pop), `update` every
//! frame, then draw with the values from `pose`.

#[derive(Copy, Clone, Debug)]
pub struct Jiggle {
    squash: f32,
    v_squash: f32,
    tilt: f32,
    v_tilt: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub idle_scale: f32,
    pub idle_bob: f32,
    pub idle_hz: f32,
    t: f32,
}

#[derive(Copy, Clone, Debug)]
pub struct Pose {
    pub sx: f32,
    pub sy: f32,
    pub rot_deg: f32,
    pub bob_y: f32,
}

impl Pose {
    pub const IDENTITY: Pose = Pose { sx: 1.0, sy: 1.0, rot_deg: 0.0, bob_y: 0.0 };
}

impl Jiggle {
    pub fn new(stiffness: f32, damping: f32, idle_scale: f32, idle_bob: f32, idle_hz: f32) -> Jiggle {
        Jiggle { squash: 0.0, v_squash: 0.0, tilt: 0.0, v_tilt: 0.0, stiffness, damping, idle_scale, idle_bob, idle_hz, t: 0.0 }
    }
    /// Soft and wobbly: heroes, pickups.
    pub fn jelly() -> Jiggle {
        Jiggle::new(150.0, 6.0, 0.03, 4.0, 0.9)
    }
    /// Snappy bounce: UI badges, children.
    pub fn bouncy() -> Jiggle {
        Jiggle::new(260.0, 9.0, 0.04, 5.0, 1.4)
    }
    /// Heavy and slow: the boss.
    pub fn heavy() -> Jiggle {
        Jiggle::new(90.0, 5.0, 0.02, 6.0, 0.5)
    }
    /// Offset the idle cycle so a row of sprites does not bob in lock-step.
    pub fn with_phase(mut self, phase: f32) -> Jiggle {
        self.t = phase;
        self
    }
    /// Push the spring: `squash` > 0 stretches wide and short, < 0 tall and thin; `tilt` is degrees per second.
    pub fn kick(&mut self, squash: f32, tilt: f32) {
        self.v_squash += squash;
        self.v_tilt += tilt;
    }
    pub fn update(&mut self, dt: f32) {
        let dt = dt.clamp(0.0, 1.0 / 20.0);
        self.t += dt;
        // two sub-steps keep the semi-implicit Euler stable at the stiffest preset
        let h = dt * 0.5;
        for _ in 0..2 {
            let a = -self.stiffness * self.squash - self.damping * self.v_squash;
            self.v_squash += a * h;
            self.squash += self.v_squash * h;
            let a2 = -self.stiffness * self.tilt - self.damping * self.v_tilt;
            self.v_tilt += a2 * h;
            self.tilt += self.v_tilt * h;
        }
        self.squash = self.squash.clamp(-0.6, 0.6);
        self.tilt = self.tilt.clamp(-40.0, 40.0);
    }
    pub fn pose(&self) -> Pose {
        let wave = (self.t * self.idle_hz * std::f32::consts::TAU).sin();
        let breathe = wave * self.idle_scale;
        Pose {
            sx: 1.0 + self.squash + breathe,
            sy: 1.0 - self.squash * 0.8 - breathe,
            rot_deg: self.tilt,
            bob_y: wave * self.idle_bob,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kick_settles_back_to_rest() {
        let mut j = Jiggle::new(150.0, 6.0, 0.0, 0.0, 1.0);
        j.kick(4.0, 200.0);
        let mut peak: f32 = 0.0;
        for _ in 0..30 {
            j.update(1.0 / 60.0);
            peak = peak.max(j.pose().sx);
        }
        assert!(peak > 1.02, "the kick must be visible, got {}", peak);
        for _ in 0..240 {
            j.update(1.0 / 60.0);
        }
        let p = j.pose();
        assert!((p.sx - 1.0).abs() < 0.01 && p.rot_deg.abs() < 0.5, "should settle: {:?}", p);
    }

    #[test]
    fn stays_finite_with_huge_dt() {
        let mut j = Jiggle::bouncy();
        j.kick(50.0, 5000.0);
        for _ in 0..100 {
            j.update(10.0);
        }
        let p = j.pose();
        assert!(p.sx.is_finite() && p.sy.is_finite() && p.rot_deg.is_finite());
    }
}
