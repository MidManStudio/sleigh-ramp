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

// =================================================================================================
//  ENEMY TUNING.  Plain numbers: change one, push, done.
//  "Level" = how many bosses you have beaten in this run (it starts at 0).
// =================================================================================================

// ---- the boss ---------------------------------------------------------------------------------
/// Boss health at level 0. The plain candy cane does 1 damage a hit, about 3.5 hits a second, so a fight lasts
/// roughly HP / 3.5 seconds when you aim well, about double if you miss half. (Before: 18 HP, a 5 second fight.)
pub const BOSS_HP_BASE: i32 = 110;
/// Extra boss health for every level.
pub const BOSS_HP_PER_LEVEL: i32 = 30;
/// One dial for all boss health. 2.0 = twice the health, 0.5 = half.
pub const BOSS_HP_MULT: f32 = 1.0;

/// Seconds between boss attacks are multiplied by this. LOWER = he shoots faster (0.7 = 30% faster).
pub const BOSS_FIRE_COOLDOWN_MULT: f32 = 0.85;
/// Each level shortens his attack gaps by this fraction, up to BOSS_FIRE_RAMP_MAX_LEVELS levels.
pub const BOSS_FIRE_RAMP_PER_LEVEL: f32 = 0.03;
pub const BOSS_FIRE_RAMP_MAX_LEVELS: u32 = 8;
/// He never waits less than this between attacks, whatever the numbers above say.
pub const BOSS_FIRE_MIN_COOLDOWN: f32 = 0.18;
/// Boss bullet speed. 1.0 = as before, 1.3 = 30% faster.
pub const BOSS_BULLET_SPEED_MULT: f32 = 1.1;

/// Seconds he sticks with one attack before switching to the next.
pub const BOSS_PATTERN_SECS: f32 = 3.2;
/// Below this fraction of his health he unlocks his 4th attack, then his 5th.
pub const BOSS_PHASE2_BELOW: f32 = 0.66;
pub const BOSS_PHASE3_BELOW: f32 = 0.33;
/// How fast and how far he sweeps up and down while he fights.
pub const BOSS_SWEEP_SPEED: f32 = 0.9;
pub const BOSS_SWEEP_RANGE: f32 = 140.0;

/// Seconds of normal play before the boss shows up; each level makes it this much earlier, down to the minimum.
pub const BOSS_ARRIVES_BASE_SECS: f32 = 30.0;
pub const BOSS_ARRIVES_EARLIER_PER_LEVEL: f32 = 2.0;
pub const BOSS_ARRIVES_MIN_SECS: f32 = 20.0;

// ---- the small enemies (drones) ---------------------------------------------------------------
/// Drone health = DRONE_HP_BASE + level / DRONE_HP_LEVELS_PER_EXTRA. (Before: 1 and 3.)
pub const DRONE_HP_BASE: i32 = 3;
/// A drone gets +1 health every this many levels (1 or more).
pub const DRONE_HP_LEVELS_PER_EXTRA: u32 = 2;

/// Seconds between drone spawns at level 0, how much each level shortens that, and the shortest allowed.
/// BIGGER = fewer drones.
pub const DRONE_SPAWN_BASE_SECS: f32 = 1.6;
pub const DRONE_SPAWN_FASTER_PER_LEVEL: f32 = 0.12;
pub const DRONE_SPAWN_MIN_SECS: f32 = 0.7;

/// Drone flying speed (units a second) = DRONE_SPEED_BASE + scroll speed * DRONE_SPEED_SCROLL_FACTOR.
pub const DRONE_SPEED_BASE: f32 = 150.0;
pub const DRONE_SPEED_SCROLL_FACTOR: f32 = 0.35;

/// Seconds between a drone's shots at level 0, how much each level shortens that, and the shortest allowed.
pub const DRONE_FIRE_BASE_SECS: f32 = 1.9;
pub const DRONE_FIRE_FASTER_PER_LEVEL: f32 = 0.1;
pub const DRONE_FIRE_MIN_SECS: f32 = 0.9;
/// Drone bullet speed. 1.0 = as before.
pub const DRONE_BULLET_SPEED_MULT: f32 = 1.0;

// ---- sharpness (web build) --------------------------------------------------------------------
/// The game draws at the screen's real pixel count so art stays sharp on phones, but never above this
/// multiple of the page size. 2.0 is crisp on nearly everything. LOWER = faster but blurrier. 1.0 = old behaviour.
pub const MAX_RENDER_SCALE: f32 = 2.0;
/// true = smooth sprites (best for painted or drawn art). false = hard pixel edges (pixel art).
pub const SPRITE_SMOOTHING: bool = true;

// ---- power-ups --------------------------------------------------------------------------------
/// One dial for how often power-ups appear. 1.0 = the original rate, 0.75 = 25% fewer, 0.5 = half as many.
/// It scales both the drop chance on a drone kill and the timed pickups that fly in. (Boss rewards are unchanged.)
pub const PICKUP_RATE_MULT: f32 = 0.75;
/// Chance that a destroyed drone drops a power-up, before PICKUP_RATE_MULT is applied.
pub const PICKUP_DROP_CHANCE: f32 = 0.12;
/// A timed power-up flies in every this many seconds (picked between the two), before PICKUP_RATE_MULT is applied.
pub const PICKUP_TIMER_MIN_SECS: f32 = 11.0;
pub const PICKUP_TIMER_MAX_SECS: f32 = 16.0;

// ---- your default bullet ----------------------------------------------------------------------
/// How fast the player's default bullet (the candy cane) spins, in degrees per second. 0.0 = no spin, it just points
/// the way it flies. Negative numbers spin the other way. 600 is a bit under two turns a second.
pub const CANDY_SPIN_DEG_PER_SEC: f32 = 600.0;

// ---- the boss's "fee rain": falling bars that BLOCK YOUR SHOTS --------------------------------
// While he uses this attack he drops tall bars between you and him. Your bullets stop dead against
// them, so you have to fly to a gap (or wait for a bar to land and melt) before you can hit him.
// By default they never hurt the sleigh, so they cannot be "undodgeable".
/// Seconds between new bars while he uses this attack. BIGGER = fewer bars.
pub const RAIN_BAR_EVERY_SECS: f32 = 0.9;
pub const RAIN_BAR_WIDTH: f32 = 30.0;
/// Each bar gets a random height between these two.
pub const RAIN_BAR_MIN_HEIGHT: f32 = 140.0;
pub const RAIN_BAR_MAX_HEIGHT: f32 = 260.0;
/// How fast bars fall (units a second).
pub const RAIN_BAR_FALL_SPEED: f32 = 190.0;
/// Seconds a bar stays standing on the snow after landing, then it melts away.
pub const RAIN_BAR_LAND_SECS: f32 = 1.4;
/// Bars only appear this far in front of the sleigh and this far in front of the boss.
pub const RAIN_BAR_MIN_GAP_FROM_SLEIGH: f32 = 150.0;
pub const RAIN_BAR_MIN_GAP_FROM_BOSS: f32 = 140.0;
/// Set to true if you also want the bars to hurt the sleigh when it touches one.
pub const RAIN_BAR_HURTS_SLEIGH: bool = false;
