//! Tuning knobs. The world is a fixed 720 units tall; the width adapts to the screen.
pub const VIEW_H: f32 = 720.0;
pub const VIEW_MIN_W: f32 = 960.0;
pub const VIEW_MAX_W: f32 = 1600.0;

pub const GROUND_Y: f32 = 650.0;
pub const SLEIGH_X_FRAC: f32 = 0.22;
pub const SLEIGH_Y_MIN: f32 = 90.0;
pub const SLEIGH_Y_MAX: f32 = 470.0;
pub const SLEIGH_SPEED: f32 = 420.0;
pub const SLEIGH_RADIUS: f32 = 34.0;
pub const MAX_HP: i32 = 3;

pub const CHIMNEY_H: f32 = 44.0;
pub const GIFT_GRAVITY: f32 = 1500.0;
pub const DROP_COOLDOWN: f32 = 0.35;
/// A drop is "armed" (marker lit, gift steers into the chimney) when it would land within this many units.
pub const ARM_WINDOW: f32 = 110.0;

pub const DRONE_RADIUS: f32 = 28.0;
pub const BOSS_RADIUS: f32 = 95.0;
pub const BASE_SCROLL: f32 = 210.0;
pub const MAX_SCROLL: f32 = 400.0;
