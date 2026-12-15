//! The whole game simulation. No raylib: the renderer reads these structs and the audio layer drains `events`.
use crate::brand;
use crate::config::*;
use crate::jiggle::Jiggle;
use crate::projectile::*;
use crate::rng::Rng;
use crate::v2::V2;

const BOSS_ID: u32 = 0xB055;
const DROP_VY0: f32 = 60.0;
const MAX_PARTICLES: usize = 360;
const BOSS_WEAPONS: [&WeaponDef; 5] = [&E_FEES, &E_FORMS, &E_BILLS, &E_RAIN, &E_RING];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Playing,
    Paused,
    GameOver,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PickupKind {
    Fan,
    Beam,
    Homing,
    Buddy,
    Shield,
    Heart,
}

impl PickupKind {
    pub fn label(self) -> &'static str {
        match self {
            PickupKind::Fan => "SNOW FAN",
            PickupKind::Beam => "MOON BEAM",
            PickupKind::Homing => "SEEKER BAUBLE",
            PickupKind::Buddy => "MOON BUDDY",
            PickupKind::Shield => "HODL SHIELD",
            PickupKind::Heart => "EXTRA LIFE",
        }
    }
}

/// Things that happened this frame. The audio layer drains these.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Event {
    Start,
    Shoot,
    Drop,
    Deliver,
    Miss,
    PlayerHit,
    Pickup,
    DroneDown,
    BossHit,
    BossDown,
    BossEnter,
    GameOver,
}

/// What the player asked for this frame, already translated from keys, mouse or touch.
#[derive(Copy, Clone, Debug, Default)]
pub struct Input {
    /// -1 up .. +1 down (keyboard)
    pub move_y: f32,
    /// world-space y to fly toward (touch drag); wins over `move_y`
    pub target_y: Option<f32>,
    pub drop: bool,
    pub pause: bool,
    pub confirm: bool,
}

pub struct Sleigh {
    pub pos: V2,
    pub vy: f32,
    pub hp: i32,
    pub invuln: f32,
    pub shield: bool,
    pub weapon: WeaponId,
    pub weapon_time: f32,
    pub fire_cd: f32,
    pub drop_cd: f32,
    pub buddy_time: f32,
    pub buddy_cd: f32,
    pub jiggle: Jiggle,
}

impl Sleigh {
    fn new(view_w: f32) -> Sleigh {
        Sleigh {
            pos: V2::new(sleigh_x(view_w), 300.0),
            vy: 0.0,
            hp: MAX_HP,
            invuln: 0.0,
            shield: false,
            weapon: WeaponId::Candy,
            weapon_time: 0.0,
            fire_cd: 0.3,
            drop_cd: 0.0,
            buddy_time: 0.0,
            buddy_cd: 0.0,
            jiggle: Jiggle::jelly(),
        }
    }
    /// Where the MoonPay-style helper orb floats.
    pub fn buddy_pos(&self, time: f32) -> V2 {
        V2::new(self.pos.x - 80.0, self.pos.y - 72.0 + (time * 3.0).sin() * 10.0)
    }
}

pub fn sleigh_x(view_w: f32) -> f32 {
    (view_w * SLEIGH_X_FRAC).clamp(170.0, 400.0)
}

pub struct House {
    pub id: u32,
    pub x: f32,
    pub w: f32,
    /// body height from the ground to the roof line
    pub h: f32,
    pub chimney_dx: f32,
    pub variant: u8,
    pub delivered: bool,
    pub child: Jiggle,
    pub badge: Jiggle,
    pub badge_t: f32,
}

impl House {
    /// Top opening of the chimney (where gifts go in).
    pub fn mouth(&self) -> V2 {
        V2::new(self.x + self.chimney_dx, GROUND_Y - self.h - CHIMNEY_H)
    }
    pub fn roof_y(&self) -> f32 {
        GROUND_Y - self.h
    }
}

pub struct Gift {
    pub pos: V2,
    pub vel: V2,
    pub rot: f32,
    pub spin: f32,
    pub dead: bool,
    pub jiggle: Jiggle,
}

pub struct Drone {
    pub id: u32,
    pub pos: V2,
    pub base_y: f32,
    pub t: f32,
    pub hp: i32,
    pub fire_cd: f32,
    pub flash: f32,
    pub jiggle: Jiggle,
}

pub struct Pickup {
    pub pos: V2,
    pub kind: PickupKind,
    pub t: f32,
    pub taken: bool,
    pub jiggle: Jiggle,
}

pub struct Boss {
    pub active: bool,
    pub pos: V2,
    pub hp: i32,
    pub max_hp: i32,
    pub t: f32,
    pub fire_cd: f32,
    pub pattern: usize,
    pub pattern_t: f32,
    pub flash: f32,
    pub in_place: bool,
    pub jiggle: Jiggle,
}

impl Boss {
    fn idle() -> Boss {
        Boss { active: false, pos: V2::new(2000.0, 320.0), hp: 0, max_hp: 1, t: 0.0, fire_cd: 1.0, pattern: 0, pattern_t: 0.0, flash: 0.0, in_place: false, jiggle: Jiggle::heavy() }
    }
}

pub struct FloatText {
    pub pos: V2,
    pub life: f32,
    pub max_life: f32,
    pub text: String,
    /// palette index chosen by the renderer: 0 gold, 1 purple, 2 white, 3 mint, 4 pink
    pub hue: u8,
}

pub struct Particle {
    pub pos: V2,
    pub vel: V2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub hue: u8,
}

/// A tall bar dropped by the boss's "fee rain". It blocks the player's bullets (and only hurts the sleigh if
/// RAIN_BAR_HURTS_SLEIGH is on). `pos` is the centre.
pub struct Barrier {
    pub pos: V2,
    pub w: f32,
    pub h: f32,
    pub landed: bool,
    /// seconds since it touched the snow
    pub land_t: f32,
    pub flash: f32,
    pub jiggle: Jiggle,
}

impl Barrier {
    /// Does a circle at `p` with radius `r` touch this bar?
    pub fn blocks(&self, p: V2, r: f32) -> bool {
        let cx = p.x.clamp(self.pos.x - self.w * 0.5, self.pos.x + self.w * 0.5);
        let cy = p.y.clamp(self.pos.y - self.h * 0.5, self.pos.y + self.h * 0.5);
        let (dx, dy) = (cx - p.x, cy - p.y);
        dx * dx + dy * dy < r * r
    }
}

pub struct Game {
    pub screen: Screen,
    pub view_w: f32,
    pub time: f32,
    pub menu_t: f32,
    pub over_t: f32,
    pub hint_t: f32,
    pub boss_banner: f32,
    pub shake: f32,

    pub score: u32,
    pub hi_score: u32,
    pub new_record: bool,
    pub combo: u32,
    pub best_combo: u32,
    pub delivered: u32,
    pub level: u32,
    pub scroll: f32,
    pub dist: f32,

    pub sleigh: Sleigh,
    pub houses: Vec<House>,
    pub gifts: Vec<Gift>,
    pub drones: Vec<Drone>,
    pub pickups: Vec<Pickup>,
    pub bullets: Vec<Bullet>,
    pub boss: Boss,
    pub texts: Vec<FloatText>,
    pub particles: Vec<Particle>,
    pub barriers: Vec<Barrier>,
    pub events: Vec<Event>,

    rng: Rng,
    run_time: f32,
    drone_cd: f32,
    pickup_cd: f32,
    next_id: u32,
    score_acc: f32,
    shoot_sfx_cd: f32,
    last_dt: f32,
}

/// Seconds for a gift to fall `dy` units from vertical speed `vy0`.
pub fn fall_time(dy: f32, vy0: f32) -> f32 {
    ((vy0 * vy0 + 2.0 * GIFT_GRAVITY * dy.max(0.0)).sqrt() - vy0) / GIFT_GRAVITY
}

fn boss_after(level: u32) -> f32 {
    (BOSS_ARRIVES_BASE_SECS - BOSS_ARRIVES_EARLIER_PER_LEVEL * level as f32).max(BOSS_ARRIVES_MIN_SECS)
}

/// Scales the speed of bullets that were just fired (the enemy speed knobs in config.rs use this).
fn scale_speed(bullets: &mut [Bullet], mult: f32) {
    if (mult - 1.0).abs() < 1e-6 {
        return;
    }
    for b in bullets {
        b.vel = b.vel * mult;
    }
}

impl Game {
    pub fn new(seed: u32, hi_score: u32) -> Game {
        let view_w = 1280.0;
        Game {
            screen: Screen::Menu,
            view_w,
            time: 0.0,
            menu_t: 0.0,
            over_t: 0.0,
            hint_t: 0.0,
            boss_banner: 0.0,
            shake: 0.0,
            score: 0,
            hi_score,
            new_record: false,
            combo: 0,
            best_combo: 0,
            delivered: 0,
            level: 0,
            scroll: BASE_SCROLL,
            dist: 0.0,
            sleigh: Sleigh::new(view_w),
            houses: Vec::new(),
            gifts: Vec::new(),
            drones: Vec::new(),
            pickups: Vec::new(),
            bullets: Vec::new(),
            boss: Boss::idle(),
            texts: Vec::new(),
            particles: Vec::new(),
            barriers: Vec::new(),
            events: Vec::new(),
            rng: Rng::new(seed),
            run_time: 0.0,
            drone_cd: 2.0,
            pickup_cd: 9.0,
            next_id: 1,
            score_acc: 0.0,
            shoot_sfx_cd: 0.0,
            last_dt: 1.0 / 60.0,
        }
    }

    pub fn set_view(&mut self, w: f32) {
        self.view_w = w.clamp(VIEW_MIN_W, VIEW_MAX_W);
    }

    pub fn start_run(&mut self) {
        let hi = self.hi_score;
        let vw = self.view_w;
        self.score = 0;
        self.new_record = false;
        self.combo = 0;
        self.best_combo = 0;
        self.delivered = 0;
        self.level = 0;
        self.scroll = BASE_SCROLL;
        self.dist = 0.0;
        self.hint_t = 0.0;
        self.boss_banner = 0.0;
        self.shake = 0.0;
        self.sleigh = Sleigh::new(vw);
        self.houses.clear();
        self.gifts.clear();
        self.drones.clear();
        self.pickups.clear();
        self.bullets.clear();
        self.texts.clear();
        self.particles.clear();
        self.barriers.clear();
        self.boss = Boss::idle();
        self.run_time = 0.0;
        self.drone_cd = 2.5;
        self.pickup_cd = 9.0;
        self.score_acc = 0.0;
        self.hi_score = hi;
        let mut end = 520.0;
        while end < vw + 260.0 {
            let gap = self.rng.range(120.0, 200.0);
            end = self.spawn_house(end + gap);
        }
        self.screen = Screen::Playing;
        self.events.push(Event::Start);
    }

    pub fn update(&mut self, dt: f32, input: &Input) {
        let dt = dt.clamp(0.0, 0.05);
        self.time += dt;
        match self.screen {
            Screen::Menu => {
                self.menu_t += dt;
                self.tick_cosmetics(dt);
                if input.confirm {
                    self.start_run();
                }
            }
            Screen::Paused => {
                if input.pause || input.confirm {
                    self.screen = Screen::Playing;
                }
            }
            Screen::GameOver => {
                self.over_t += dt;
                self.tick_cosmetics(dt);
                if input.confirm && self.over_t > 0.7 {
                    self.start_run();
                }
            }
            Screen::Playing => {
                if input.pause {
                    self.screen = Screen::Paused;
                    return;
                }
                self.step(dt, input);
            }
        }
    }

    fn step(&mut self, dt: f32, input: &Input) {
        self.hint_t += dt;
        self.last_dt = dt;
        let target_scroll = (BASE_SCROLL + 16.0 * self.level as f32).min(MAX_SCROLL);
        self.scroll += (target_scroll - self.scroll) * (dt * 1.5).min(1.0);
        self.dist += self.scroll * dt;
        self.score_acc += self.scroll * dt * 0.02;
        if self.score_acc >= 1.0 {
            let n = self.score_acc as u32;
            self.score += n;
            self.score_acc -= n as f32;
        }

        self.move_sleigh(dt, input);
        self.update_houses(dt);
        if input.drop {
            self.try_drop();
        }
        self.shoot(dt);
        self.update_gifts(dt);
        self.update_enemies(dt);
        self.update_boss(dt);
        self.update_barriers(dt);
        self.update_bullets(dt);
        self.update_pickups(dt);
        self.collide();
        self.tick_cosmetics(dt);
    }

    // ---- sleigh ------------------------------------------------------------------------------

    fn move_sleigh(&mut self, dt: f32, input: &Input) {
        let vw = self.view_w;
        let s = &mut self.sleigh;
        s.pos.x = sleigh_x(vw);
        let old = s.pos.y;
        if let Some(ty) = input.target_y {
            let ty = ty.clamp(SLEIGH_Y_MIN, SLEIGH_Y_MAX);
            s.pos.y += (ty - s.pos.y) * (dt * 9.0).min(1.0);
        } else {
            s.pos.y += input.move_y.clamp(-1.0, 1.0) * SLEIGH_SPEED * dt;
        }
        s.pos.y = s.pos.y.clamp(SLEIGH_Y_MIN, SLEIGH_Y_MAX);
        s.vy = (s.pos.y - old) / dt.max(1e-4);
        // lean into the climb or dive: the spring settles at a tilt proportional to vertical speed
        s.jiggle.kick(0.0, s.vy * 4.5 * dt);
        s.invuln = (s.invuln - dt).max(0.0);
    }

    fn shoot(&mut self, dt: f32) {
        let time = self.time;
        let s = &mut self.sleigh;
        s.fire_cd -= dt;
        s.drop_cd -= dt;
        self.shoot_sfx_cd -= dt;
        if s.weapon != WeaponId::Candy {
            s.weapon_time -= dt;
            if s.weapon_time <= 0.0 {
                s.weapon = WeaponId::Candy;
            }
        }
        if s.fire_cd <= 0.0 {
            let def = weapon_def(s.weapon);
            fire(def, V2::new(s.pos.x + 72.0, s.pos.y + 4.0), V2::new(1.0, 0.0), Owner::Player, &mut self.bullets);
            s.fire_cd = def.cooldown;
            if self.shoot_sfx_cd <= 0.0 {
                self.events.push(Event::Shoot);
                self.shoot_sfx_cd = 0.18;
            }
        }
        if s.buddy_time > 0.0 {
            s.buddy_time -= dt;
            s.buddy_cd -= dt;
            if s.buddy_cd <= 0.0 {
                s.buddy_cd = W_BUDDY.cooldown;
                let bp = s.buddy_pos(time);
                fire(&W_BUDDY, bp, V2::new(1.0, 0.0), Owner::Player, &mut self.bullets);
            }
        }
    }

    // ---- houses and gifts ----------------------------------------------------------------------

    /// Adds a house starting at `x`; returns where it ends.
    fn spawn_house(&mut self, x: f32) -> f32 {
        let w = self.rng.range(200.0, 260.0);
        let h = self.rng.range(110.0, 170.0);
        let id = self.next_id;
        self.next_id += 1;
        let phase = self.rng.f32();
        let house = House {
            id,
            x,
            w,
            h,
            chimney_dx: self.rng.range(w * 0.55, w * 0.8),
            variant: self.rng.below(3) as u8,
            delivered: false,
            child: Jiggle::bouncy().with_phase(phase),
            badge: Jiggle::bouncy().with_phase(phase + 0.3),
            badge_t: 0.0,
        };
        self.houses.push(house);
        x + w
    }

    fn update_houses(&mut self, dt: f32) {
        let sc = self.scroll;
        for h in &mut self.houses {
            h.x -= sc * dt;
            h.child.update(dt);
            h.badge.update(dt);
            h.badge_t = (h.badge_t - dt).max(0.0);
        }
        self.houses.retain(|h| h.x + h.w > -80.0);
        let mut end = self.houses.iter().map(|h| h.x + h.w).fold(f32::MIN, f32::max);
        if self.houses.is_empty() {
            end = 0.0;
        }
        while end < self.view_w + 260.0 {
            let gap = self.rng.range(250.0, 390.0);
            end = self.spawn_house(end + gap);
        }
    }

    fn drop_origin(&self) -> V2 {
        V2::new(self.sleigh.pos.x + 10.0, self.sleigh.pos.y + 46.0)
    }

    /// If a gift dropped right now would land in this chimney (within the arming window), returns the
    /// horizontal gap the drop assist will close. The renderer lights the chimney marker when this is `Some`.
    pub fn drop_window(&self, h: &House) -> Option<f32> {
        if h.delivered {
            return None;
        }
        let m = h.mouth();
        let start = self.drop_origin();
        let dy = m.y - start.y;
        if dy < 40.0 {
            return None;
        }
        let t = fall_time(dy, DROP_VY0);
        let dx = (m.x - self.scroll * t) - start.x;
        if dx.abs() <= ARM_WINDOW {
            Some(dx)
        } else {
            None
        }
    }

    fn try_drop(&mut self) {
        if self.sleigh.drop_cd > 0.0 {
            return;
        }
        self.sleigh.drop_cd = DROP_COOLDOWN;
        let start = self.drop_origin();
        let mut vel = V2::new(0.0, DROP_VY0);
        let mut best = f32::MAX;
        let mut assist: Option<(f32, f32)> = None; // (dx, mouth y)
        for h in &self.houses {
            if let Some(dx) = self.drop_window(h) {
                if dx.abs() < best {
                    best = dx.abs();
                    assist = Some((dx, h.mouth().y));
                }
            }
        }
        if let Some((dx, my)) = assist {
            let t = fall_time(my - start.y, DROP_VY0).max(0.05);
            vel.x = (dx / t).clamp(-500.0, 500.0);
        }
        self.gifts.push(Gift { pos: start, vel, rot: 0.0, spin: self.rng.range(-240.0, 240.0), dead: false, jiggle: Jiggle::bouncy() });
        self.sleigh.jiggle.kick(-2.0, 0.0);
        self.events.push(Event::Drop);
    }

    fn update_gifts(&mut self, dt: f32) {
        for g in &mut self.gifts {
            g.vel.y += GIFT_GRAVITY * dt;
            g.pos += g.vel * dt;
            g.rot += g.spin * dt;
            g.jiggle.update(dt);
        }
        for gi in 0..self.gifts.len() {
            let gp = self.gifts[gi].pos;
            let vy = self.gifts[gi].vel.y;
            let mut delivered_to: Option<usize> = None;
            for hi in 0..self.houses.len() {
                if self.houses[hi].delivered {
                    continue;
                }
                let m = self.houses[hi].mouth();
                if vy > 0.0 && (gp.x - m.x).abs() < 36.0 && (gp.y - m.y).abs() < 30.0 {
                    delivered_to = Some(hi);
                    break;
                }
            }
            if let Some(hi) = delivered_to {
                self.gifts[gi].dead = true;
                self.deliver(hi);
                continue;
            }
            let mut landed = gp.y >= GROUND_Y - 6.0;
            if !landed {
                landed = self.houses.iter().any(|h| gp.x > h.x && gp.x < h.x + h.w && gp.y >= h.roof_y() - 6.0);
            }
            if landed {
                self.gifts[gi].dead = true;
                self.miss(gp);
            }
        }
        self.gifts.retain(|g| !g.dead);
    }

    fn deliver(&mut self, hi: usize) {
        self.houses[hi].delivered = true;
        self.combo += 1;
        self.best_combo = self.best_combo.max(self.combo);
        self.delivered += 1;
        let pts = 100 + 50 * (self.combo - 1).min(6);
        self.score += pts;
        let m = self.houses[hi].mouth();
        self.houses[hi].child.kick(5.0, 120.0);
        self.houses[hi].badge.kick(8.0, -200.0);
        self.houses[hi].badge_t = 3.5;
        let cheer = brand::DELIVERY_CHEERS[self.rng.below(brand::DELIVERY_CHEERS.len())];
        self.add_text(m + V2::new(0.0, -34.0), format!("{} +{}", cheer, pts), 0);
        self.burst(m, 24, 330.0);
        self.events.push(Event::Deliver);
    }

    fn miss(&mut self, at: V2) {
        self.combo = 0;
        self.add_text(V2::new(at.x, at.y - 20.0), "MISS".to_string(), 4);
        self.events.push(Event::Miss);
    }

    // ---- enemies -------------------------------------------------------------------------------

    fn update_enemies(&mut self, dt: f32) {
        if !self.boss.active {
            self.run_time += dt;
            self.drone_cd -= dt;
            if self.drone_cd <= 0.0 {
                self.spawn_drone();
                let base = (DRONE_SPAWN_BASE_SECS - DRONE_SPAWN_FASTER_PER_LEVEL * self.level as f32).max(DRONE_SPAWN_MIN_SECS);
                self.drone_cd = base * self.rng.range(0.8, 1.2);
            }
            if self.run_time > boss_after(self.level) {
                self.start_boss();
            }
        }
        let sp = self.sleigh.pos;
        let vw = self.view_w;
        let sc = self.scroll;
        let level = self.level;
        for d in &mut self.drones {
            d.t += dt;
            d.pos.x -= (DRONE_SPEED_BASE + sc * DRONE_SPEED_SCROLL_FACTOR) * dt;
            d.pos.y = d.base_y + (d.t * 2.2).sin() * 38.0;
            d.flash = (d.flash - dt).max(0.0);
            d.jiggle.update(dt);
            d.fire_cd -= dt;
            if d.fire_cd <= 0.0 && d.pos.x < vw - 60.0 && d.pos.x > sp.x + 200.0 {
                let before = self.bullets.len();
                fire(&E_DRONE, d.pos, sp - d.pos, Owner::Enemy, &mut self.bullets);
                scale_speed(&mut self.bullets[before..], DRONE_BULLET_SPEED_MULT);
                d.fire_cd = (DRONE_FIRE_BASE_SECS - DRONE_FIRE_FASTER_PER_LEVEL * level as f32).max(DRONE_FIRE_MIN_SECS) * self.rng.range(0.8, 1.3);
            }
        }
        self.drones.retain(|d| d.pos.x > -90.0 && d.hp > 0);
    }

    fn spawn_drone(&mut self) {
        let id = self.next_id;
        self.next_id += 1;
        let y = self.rng.range(120.0, 450.0);
        let hp = (DRONE_HP_BASE + (self.level / DRONE_HP_LEVELS_PER_EXTRA.max(1)) as i32).max(1);
        let phase = self.rng.f32();
        self.drones.push(Drone {
            id,
            pos: V2::new(self.view_w + 60.0, y),
            base_y: y,
            t: self.rng.range(0.0, 6.0),
            hp,
            fire_cd: self.rng.range(1.0, 2.0),
            flash: 0.0,
            jiggle: Jiggle::jelly().with_phase(phase),
        });
    }

    fn kill_drone(&mut self, di: usize) {
        let pos = self.drones[di].pos;
        self.drones[di].hp = 0;
        self.score += 50;
        self.events.push(Event::DroneDown);
        self.burst(pos, 12, 260.0);
        if self.rng.chance(PICKUP_DROP_CHANCE * PICKUP_RATE_MULT) {
            self.spawn_pickup_at(pos);
        }
    }

    fn start_boss(&mut self) {
        let hp = (((BOSS_HP_BASE + BOSS_HP_PER_LEVEL * self.level as i32) as f32) * BOSS_HP_MULT).round().max(1.0) as i32;
        self.boss = Boss { active: true, pos: V2::new(self.view_w + 260.0, 320.0), hp, max_hp: hp, ..Boss::idle() };
        self.boss.fire_cd = 1.2;
        self.boss_banner = 2.6;
        self.events.push(Event::BossEnter);
    }

    fn update_boss(&mut self, dt: f32) {
        self.boss_banner = (self.boss_banner - dt).max(0.0);
        if !self.boss.active {
            return;
        }
        let vw = self.view_w;
        let level = self.level;
        let sp = self.sleigh.pos;
        let b = &mut self.boss;
        b.t += dt;
        b.flash = (b.flash - dt).max(0.0);
        b.jiggle.update(dt);
        let home_x = vw - 190.0;
        if !b.in_place {
            b.pos.x -= 260.0 * dt;
            if b.pos.x <= home_x {
                b.pos.x = home_x;
                b.in_place = true;
            }
            return;
        }
        b.pos.y = 300.0 + (b.t * BOSS_SWEEP_SPEED).sin() * BOSS_SWEEP_RANGE;
        let ratio = b.hp as f32 / b.max_hp as f32;
        let avail = if ratio > BOSS_PHASE2_BELOW {
            3
        } else if ratio > BOSS_PHASE3_BELOW {
            4
        } else {
            5
        };
        b.pattern_t += dt;
        if b.pattern_t > BOSS_PATTERN_SECS {
            b.pattern_t = 0.0;
            b.pattern = (b.pattern + 1) % avail;
        }
        if b.pattern >= avail {
            b.pattern = 0;
        }
        b.fire_cd -= dt;
        let mut drop_bar = false;
        if b.fire_cd <= 0.0 {
            let def = BOSS_WEAPONS[b.pattern];
            if def.pattern == Pattern::Rain {
                // "Fee rain" drops blocking bars (see spawn_barrier) instead of bullets
                b.fire_cd = RAIN_BAR_EVERY_SECS;
                drop_bar = true;
                b.jiggle.kick(1.2, 0.0);
            } else {
                let ramp = 1.0 - BOSS_FIRE_RAMP_PER_LEVEL * level.min(BOSS_FIRE_RAMP_MAX_LEVELS) as f32;
                b.fire_cd = (def.cooldown * BOSS_FIRE_COOLDOWN_MULT * ramp).max(BOSS_FIRE_MIN_COOLDOWN);
                let (origin, aim) = match def.pattern {
                    Pattern::Aimed => {
                        let o = b.pos + V2::new(-70.0, 10.0);
                        (o, sp - o)
                    }
                    _ => (b.pos + V2::new(-70.0, 10.0), V2::new(-1.0, 0.0)),
                };
                let before = self.bullets.len();
                fire(def, origin, aim, Owner::Enemy, &mut self.bullets);
                scale_speed(&mut self.bullets[before..], BOSS_BULLET_SPEED_MULT);
                b.jiggle.kick(1.2, 0.0);
            }
        }
        if drop_bar {
            self.spawn_barrier();
        }
    }

    /// Drops one tall bar somewhere between the sleigh and the boss (never on top of another bar).
    fn spawn_barrier(&mut self) {
        let lo = self.sleigh.pos.x + RAIN_BAR_MIN_GAP_FROM_SLEIGH;
        let hi = (self.boss.pos.x - RAIN_BAR_MIN_GAP_FROM_BOSS).max(lo + 20.0);
        for _ in 0..8 {
            let x = self.rng.range(lo, hi);
            if self.barriers.iter().all(|b| (b.pos.x - x).abs() > RAIN_BAR_WIDTH * 2.5) {
                let h = self.rng.range(RAIN_BAR_MIN_HEIGHT, RAIN_BAR_MAX_HEIGHT.max(RAIN_BAR_MIN_HEIGHT));
                self.barriers.push(Barrier { pos: V2::new(x, -h * 0.5 - 10.0), w: RAIN_BAR_WIDTH, h, landed: false, land_t: 0.0, flash: 0.0, jiggle: Jiggle::bouncy() });
                return;
            }
        }
    }

    fn update_barriers(&mut self, dt: f32) {
        let mut thud = false;
        for b in &mut self.barriers {
            b.jiggle.update(dt);
            b.flash = (b.flash - dt).max(0.0);
            if b.landed {
                b.land_t += dt;
            } else {
                b.pos.y += RAIN_BAR_FALL_SPEED * dt;
                if b.pos.y + b.h * 0.5 >= GROUND_Y {
                    b.pos.y = GROUND_Y - b.h * 0.5;
                    b.landed = true;
                    b.jiggle.kick(2.0, 0.0);
                    thud = true;
                }
            }
        }
        if thud {
            self.shake = self.shake.max(0.12);
        }
        self.barriers.retain(|b| !(b.landed && b.land_t > RAIN_BAR_LAND_SECS));
    }

    fn hit_boss(&mut self, dmg: i32, at: V2) {
        self.boss.hp -= dmg;
        self.boss.flash = 0.1;
        self.boss.jiggle.kick(1.5, 60.0);
        self.score += 5;
        self.events.push(Event::BossHit);
        self.spark(at);
        if self.boss.hp <= 0 {
            self.boss_down();
        }
    }

    fn boss_down(&mut self) {
        self.boss.active = false;
        self.barriers.clear();
        let pos = self.boss.pos;
        self.score += 500 + 250 * self.level;
        self.add_text(V2::new(pos.x - 120.0, pos.y - 110.0), format!("{} {}", brand::BOSS_NAME, brand::BOSS_DEFEATED), 0);
        self.burst(pos, 60, 520.0);
        self.spawn_pickup_at(pos + V2::new(-40.0, 0.0));
        self.spawn_pickup_at(pos + V2::new(40.0, 60.0));
        self.level += 1;
        self.run_time = 0.0;
        self.drone_cd = 2.5;
        // mark, don't remove: collide() is still walking the bullet list by index
        for b in &mut self.bullets {
            if b.owner == Owner::Enemy {
                b.dead = true;
            }
        }
        self.shake = 0.5;
        self.events.push(Event::BossDown);
    }

    // ---- bullets, pickups, collisions -------------------------------------------------------------

    fn update_bullets(&mut self, dt: f32) {
        let mut targets: Vec<V2> = self.drones.iter().filter(|d| d.hp > 0).map(|d| d.pos).collect();
        if self.boss.active {
            targets.push(self.boss.pos);
        }
        let vw = self.view_w;
        for b in &mut self.bullets {
            let tgt = if b.homing > 0.0 && b.owner == Owner::Player {
                targets
                    .iter()
                    .copied()
                    .filter(|t| t.x > b.pos.x - 40.0)
                    .min_by(|a, c| a.dist(b.pos).partial_cmp(&c.dist(b.pos)).unwrap_or(std::cmp::Ordering::Equal))
            } else {
                None
            };
            b.update(dt, tgt, vw);
        }
        self.bullets.retain(|b| !b.dead);
    }

    fn random_pickup_kind(&mut self) -> PickupKind {
        let mut bag = vec![PickupKind::Fan, PickupKind::Fan, PickupKind::Fan, PickupKind::Beam, PickupKind::Beam, PickupKind::Homing, PickupKind::Homing, PickupKind::Buddy, PickupKind::Buddy];
        if !self.sleigh.shield {
            bag.push(PickupKind::Shield);
            bag.push(PickupKind::Shield);
        }
        if self.sleigh.hp < MAX_HP {
            bag.push(PickupKind::Heart);
            bag.push(PickupKind::Heart);
        }
        bag[self.rng.below(bag.len())]
    }

    fn spawn_pickup_at(&mut self, pos: V2) {
        let kind = self.random_pickup_kind();
        let phase = self.rng.f32();
        self.pickups.push(Pickup { pos, kind, t: 0.0, taken: false, jiggle: Jiggle::jelly().with_phase(phase) });
    }

    fn update_pickups(&mut self, dt: f32) {
        self.pickup_cd -= dt;
        if self.pickup_cd <= 0.0 {
            let y = self.rng.range(130.0, 430.0);
            self.spawn_pickup_at(V2::new(self.view_w + 60.0, y));
            self.pickup_cd = self.rng.range(PICKUP_TIMER_MIN_SECS, PICKUP_TIMER_MAX_SECS) / PICKUP_RATE_MULT.max(0.05);
        }
        let sc = self.scroll;
        let sp = self.sleigh.pos;
        let mut grabbed: Vec<PickupKind> = Vec::new();
        for p in &mut self.pickups {
            p.t += dt;
            p.pos.x -= sc * 0.8 * dt;
            p.jiggle.update(dt);
            if p.pos.dist(sp) < 58.0 {
                p.taken = true;
                grabbed.push(p.kind);
            }
        }
        self.pickups.retain(|p| !p.taken && p.pos.x > -80.0);
        for k in grabbed {
            self.apply_pickup(k);
        }
    }

    fn apply_pickup(&mut self, kind: PickupKind) {
        let s = &mut self.sleigh;
        match kind {
            PickupKind::Fan => {
                s.weapon = WeaponId::Fan;
                s.weapon_time = 12.0;
            }
            PickupKind::Beam => {
                s.weapon = WeaponId::Beam;
                s.weapon_time = 10.0;
            }
            PickupKind::Homing => {
                s.weapon = WeaponId::Homing;
                s.weapon_time = 12.0;
            }
            PickupKind::Buddy => {
                s.buddy_time = 15.0;
                s.buddy_cd = 0.2;
            }
            PickupKind::Shield => s.shield = true,
            PickupKind::Heart => {
                if s.hp < MAX_HP {
                    s.hp += 1;
                } else {
                    self.score += 250;
                }
            }
        }
        s.jiggle.kick(2.0, 80.0);
        let at = V2::new(s.pos.x, s.pos.y - 70.0);
        self.add_text(at, kind.label().to_string(), 1);
        self.events.push(Event::Pickup);
    }

    fn collide(&mut self) {
        // player bullets against drones and the boss
        for bi in 0..self.bullets.len() {
            if self.bullets[bi].dead || self.bullets[bi].owner != Owner::Player {
                continue;
            }
            let (bp, br, dmg) = (self.bullets[bi].pos, self.bullets[bi].radius, self.bullets[bi].damage);
            // fee-rain bars stop shots; test the end, middle and start of this frame's path so fast beams cannot skip through
            let path = self.bullets[bi].vel * self.last_dt;
            let mut stopped = false;
            for bj in 0..self.barriers.len() {
                let bar = &self.barriers[bj];
                if bar.blocks(bp, br) || bar.blocks(bp - path * 0.5, br) || bar.blocks(bp - path, br) {
                    self.barriers[bj].flash = 0.12;
                    self.barriers[bj].jiggle.kick(1.2, 0.0);
                    stopped = true;
                    break;
                }
            }
            if stopped {
                self.bullets[bi].dead = true;
                self.spark(bp);
                continue;
            }
            for di in 0..self.drones.len() {
                if self.drones[di].hp <= 0 {
                    continue;
                }
                let id = self.drones[di].id;
                if self.bullets[bi].already_hit(id) {
                    continue;
                }
                if bp.dist(self.drones[di].pos) < br + DRONE_RADIUS {
                    self.drones[di].hp -= dmg;
                    self.drones[di].flash = 0.12;
                    self.drones[di].jiggle.kick(2.5, 160.0);
                    self.bullets[bi].register_hit(id);
                    self.spark(bp);
                    if self.drones[di].hp <= 0 {
                        self.kill_drone(di);
                    }
                    if self.bullets[bi].dead {
                        break;
                    }
                }
            }
            if self.bullets[bi].dead {
                continue;
            }
            if self.boss.active && self.boss.pos.x < self.view_w + 40.0 && !self.bullets[bi].already_hit(BOSS_ID) && bp.dist(self.boss.pos) < br + BOSS_RADIUS {
                self.bullets[bi].register_hit(BOSS_ID);
                self.hit_boss(dmg, bp);
            }
        }
        // enemy bullets and drones against the sleigh
        let sp = self.sleigh.pos;
        for bi in 0..self.bullets.len() {
            if self.bullets[bi].dead || self.bullets[bi].owner != Owner::Enemy {
                continue;
            }
            if self.bullets[bi].pos.dist(sp) < self.bullets[bi].radius + SLEIGH_RADIUS {
                self.bullets[bi].dead = true;
                self.hurt();
            }
        }
        if RAIN_BAR_HURTS_SLEIGH && self.barriers.iter().any(|b| b.blocks(sp, SLEIGH_RADIUS)) {
            self.hurt();
        }
        for di in 0..self.drones.len() {
            if self.drones[di].hp > 0 && self.drones[di].pos.dist(sp) < DRONE_RADIUS + SLEIGH_RADIUS {
                self.kill_drone(di);
                self.hurt();
            }
        }
        self.drones.retain(|d| d.hp > 0);
        self.bullets.retain(|b| !b.dead);
    }

    fn hurt(&mut self) {
        if self.sleigh.invuln > 0.0 || self.screen != Screen::Playing {
            return;
        }
        let at = V2::new(self.sleigh.pos.x, self.sleigh.pos.y - 60.0);
        if self.sleigh.shield {
            self.sleigh.shield = false;
            self.sleigh.invuln = 0.9;
            self.sleigh.jiggle.kick(3.0, 100.0);
            self.add_text(at, "BLOCKED".to_string(), 2);
            self.events.push(Event::PlayerHit);
            return;
        }
        self.sleigh.hp -= 1;
        self.combo = 0;
        self.sleigh.invuln = 1.6;
        self.shake = 0.4;
        self.sleigh.jiggle.kick(-4.0, 300.0);
        self.events.push(Event::PlayerHit);
        if self.sleigh.hp <= 0 {
            self.game_over();
        }
    }

    fn game_over(&mut self) {
        self.screen = Screen::GameOver;
        self.over_t = 0.0;
        if self.score > self.hi_score {
            self.hi_score = self.score;
            self.new_record = true;
        }
        let p = self.sleigh.pos;
        self.burst(p, 40, 420.0);
        self.events.push(Event::GameOver);
    }

    // ---- effects -------------------------------------------------------------------------------

    fn add_text(&mut self, pos: V2, text: String, hue: u8) {
        self.texts.push(FloatText { pos, life: 1.3, max_life: 1.3, text, hue });
    }

    fn spark(&mut self, at: V2) {
        for _ in 0..3 {
            self.push_particle(at, 140.0, 0.25, 4.0, 2);
        }
    }

    fn burst(&mut self, at: V2, n: usize, speed: f32) {
        for _ in 0..n {
            let hue = self.rng.below(5) as u8;
            self.push_particle(at, speed, 0.9, 7.0, hue);
        }
    }

    fn push_particle(&mut self, at: V2, speed: f32, life: f32, size: f32, hue: u8) {
        if self.particles.len() >= MAX_PARTICLES {
            return;
        }
        let a = self.rng.range(0.0, std::f32::consts::TAU);
        let sp = self.rng.range(0.3, 1.0) * speed;
        let life = life * self.rng.range(0.6, 1.0);
        self.particles.push(Particle { pos: at, vel: V2::new(a.cos() * sp, a.sin() * sp - 60.0), life, max_life: life, size: size * self.rng.range(0.6, 1.2), hue });
    }

    fn tick_cosmetics(&mut self, dt: f32) {
        self.sleigh.jiggle.update(dt);
        self.shake = (self.shake - dt).max(0.0);
        for p in &mut self.particles {
            p.life -= dt;
            p.vel.y += 520.0 * dt;
            p.pos += p.vel * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
        for t in &mut self.texts {
            t.life -= dt;
            t.pos.y -= 46.0 * dt;
        }
        self.texts.retain(|t| t.life > 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle_input() -> Input {
        Input::default()
    }

    /// A tiny autopilot: fly to the next undelivered chimney's altitude and drop when the window opens.
    fn bot_input(g: &Game) -> Input {
        let mut inp = Input::default();
        inp.target_y = Some(200.0);
        for h in &g.houses {
            if !h.delivered && g.drop_window(h).is_some() {
                inp.drop = true;
            }
        }
        inp
    }

    #[test]
    fn menu_starts_a_run_on_confirm() {
        let mut g = Game::new(1, 0);
        assert_eq!(g.screen, Screen::Menu);
        g.update(0.016, &idle_input());
        assert_eq!(g.screen, Screen::Menu);
        g.update(0.016, &Input { confirm: true, ..Input::default() });
        assert_eq!(g.screen, Screen::Playing);
        assert!(!g.houses.is_empty());
        assert!(g.events.contains(&Event::Start));
    }

    #[test]
    fn pause_freezes_the_world() {
        let mut g = Game::new(2, 0);
        g.start_run();
        g.update(0.016, &Input { pause: true, ..Input::default() });
        assert_eq!(g.screen, Screen::Paused);
        let x = g.houses[0].x;
        for _ in 0..30 {
            g.update(0.016, &idle_input());
        }
        assert_eq!(g.houses[0].x, x);
        g.update(0.016, &Input { pause: true, ..Input::default() });
        assert_eq!(g.screen, Screen::Playing);
    }

    #[test]
    fn assisted_drop_delivers_a_gift() {
        let mut g = Game::new(3, 0);
        g.start_run();
        g.sleigh.pos.y = 200.0;
        let mut dropped = false;
        for _ in 0..1200 {
            let inp = bot_input(&g);
            dropped |= inp.drop;
            g.update(1.0 / 60.0, &inp);
            // keep the test about delivery, not survival
            g.sleigh.hp = MAX_HP;
            if g.delivered > 0 {
                break;
            }
        }
        assert!(dropped, "the drop window should open as a house scrolls by");
        assert!(g.delivered > 0, "an armed drop must land in the chimney");
        assert!(g.score >= 100);
        assert!(g.houses.iter().any(|h| h.delivered));
    }

    #[test]
    fn unassisted_drop_into_empty_air_is_a_miss_and_resets_combo() {
        let mut g = Game::new(4, 0);
        g.start_run();
        g.combo = 3;
        g.houses.clear();
        g.gifts.push(Gift { pos: V2::new(300.0, 600.0), vel: V2::new(0.0, 900.0), rot: 0.0, spin: 0.0, dead: false, jiggle: Jiggle::bouncy() });
        for _ in 0..20 {
            g.update(1.0 / 60.0, &idle_input());
        }
        assert_eq!(g.combo, 0);
        assert!(g.events.contains(&Event::Miss));
    }

    #[test]
    fn three_hits_end_the_run_and_set_a_record() {
        let mut g = Game::new(5, 10);
        g.start_run();
        g.score = 500;
        for _ in 0..3 {
            g.sleigh.invuln = 0.0;
            g.hurt();
        }
        assert_eq!(g.screen, Screen::GameOver);
        assert!(g.new_record);
        assert_eq!(g.hi_score, 500);
        // game over needs a short beat before a restart is accepted
        g.update(0.016, &Input { confirm: true, ..Input::default() });
        assert_eq!(g.screen, Screen::GameOver);
        for _ in 0..60 {
            g.update(0.016, &idle_input());
        }
        g.update(0.016, &Input { confirm: true, ..Input::default() });
        assert_eq!(g.screen, Screen::Playing);
        assert_eq!(g.hi_score, 500, "the record survives a restart");
        assert_eq!(g.sleigh.hp, MAX_HP);
    }

    #[test]
    fn shield_absorbs_one_hit() {
        let mut g = Game::new(6, 0);
        g.start_run();
        g.sleigh.shield = true;
        g.hurt();
        assert_eq!(g.sleigh.hp, MAX_HP);
        assert!(!g.sleigh.shield);
        g.sleigh.invuln = 0.0;
        g.hurt();
        assert_eq!(g.sleigh.hp, MAX_HP - 1);
    }

    #[test]
    fn boss_arrives_then_can_be_beaten() {
        let mut g = Game::new(7, 0);
        g.start_run();
        g.run_time = boss_after(0) + 0.1;
        g.update(0.016, &idle_input());
        assert!(g.boss.active);
        assert!(g.events.contains(&Event::BossEnter));
        for _ in 0..400 {
            g.update(0.016, &idle_input());
            g.sleigh.hp = MAX_HP;
            g.sleigh.invuln = 1.0;
            if g.boss.in_place {
                break;
            }
        }
        assert!(g.boss.in_place);
        let lvl = g.level;
        g.hit_boss(g.boss.max_hp, g.boss.pos);
        assert!(!g.boss.active);
        assert_eq!(g.level, lvl + 1);
        assert!(g.events.contains(&Event::BossDown));
        assert!(g.pickups.len() >= 2, "the boss drops rewards");
    }

    #[test]
    fn pickups_change_weapon_and_expire() {
        let mut g = Game::new(8, 0);
        g.start_run();
        g.apply_pickup(PickupKind::Fan);
        assert_eq!(g.sleigh.weapon, WeaponId::Fan);
        for _ in 0..(13 * 60) {
            g.update(1.0 / 60.0, &idle_input());
            g.sleigh.hp = MAX_HP;
            g.sleigh.invuln = 1.0;
        }
        assert_eq!(g.sleigh.weapon, WeaponId::Candy);
    }

    #[test]
    fn fee_rain_drops_bars_not_bullets() {
        let mut g = Game::new(11, 0);
        g.start_run();
        g.run_time = boss_after(0) + 0.1;
        g.update(0.016, &idle_input());
        g.boss.in_place = true;
        g.boss.hp = g.boss.max_hp / 2; // the rain attack is his 4th, unlocked below 66% health
        g.boss.pattern = 3; // the rain attack
        g.boss.pattern_t = 0.0;
        g.boss.fire_cd = 0.0;
        g.bullets.clear();
        for _ in 0..90 {
            g.update(1.0 / 60.0, &idle_input());
            g.sleigh.hp = MAX_HP;
            g.sleigh.invuln = 1.0;
            g.boss.pattern_t = 0.0; // stay on the rain attack
            assert!(g.bullets.iter().all(|b| b.owner != Owner::Enemy), "rain must not shoot bullets");
        }
        assert!(!g.barriers.is_empty(), "rain should have dropped bars");
        for b in &g.barriers {
            assert!(b.pos.x > g.sleigh.pos.x + RAIN_BAR_MIN_GAP_FROM_SLEIGH - 1.0, "bars appear in front of the sleigh");
            assert!(b.pos.x < g.boss.pos.x, "bars appear before the boss");
        }
    }

    fn standing_bar(x: f32) -> Barrier {
        Barrier { pos: V2::new(x, 330.0), w: RAIN_BAR_WIDTH, h: 200.0, landed: true, land_t: 0.0, flash: 0.0, jiggle: Jiggle::bouncy() }
    }

    /// Fires one candy-cane shot at the boss along height `y` and returns the boss's health afterwards.
    /// Steps bullets by hand so the boss stays put. The bar (if any) spans y 230..430 at x = 700.
    fn boss_hp_after_shot(y: f32, with_bar: bool) -> i32 {
        let mut g = Game::new(12, 0);
        g.start_run();
        g.boss = Boss { active: true, pos: V2::new(1000.0, 300.0), hp: 50, max_hp: 50, in_place: true, ..Boss::idle() };
        if with_bar {
            g.barriers.push(standing_bar(700.0));
        }
        g.bullets.push(Bullet::new(&W_CANDY, V2::new(660.0, y), V2::new(900.0, 0.0), Owner::Player));
        for _ in 0..60 {
            let vw = g.view_w;
            for b in &mut g.bullets {
                b.update(1.0 / 60.0, None, vw);
            }
            g.collide();
        }
        g.boss.hp
    }

    #[test]
    fn without_a_bar_the_shot_hits_the_boss() {
        assert!(boss_hp_after_shot(300.0, false) < 50, "control case: the shot should land");
    }

    #[test]
    fn a_bar_blocks_the_players_shot_and_protects_the_boss() {
        assert_eq!(boss_hp_after_shot(300.0, true), 50, "the bar must stop the shot before it reaches the boss");
    }

    #[test]
    fn a_shot_above_the_bar_still_gets_through() {
        assert!(boss_hp_after_shot(215.0, true) < 50, "a shot through the gap above the bar should hit the boss");
    }

    #[test]
    fn a_very_fast_shot_cannot_tunnel_through_a_bar() {
        let mut g = Game::new(14, 0);
        g.start_run();
        g.barriers.push(standing_bar(700.0));
        g.last_dt = 0.05;
        // 4000 units a second for 0.05 s = 200 units in one frame, far more than the bar is wide
        let mut b = Bullet::new(&W_BEAM, V2::new(790.0, 330.0), V2::new(4000.0, 0.0), Owner::Player);
        b.pos = V2::new(790.0, 330.0);
        g.bullets.push(b);
        g.collide();
        assert!(g.bullets.iter().all(|b| b.dead || b.owner != Owner::Player) || g.bullets.is_empty(), "the shot must be stopped by the bar");
        assert!(g.barriers[0].flash > 0.0, "the bar reacts to being hit");
    }

    #[test]
    fn bars_do_not_hurt_the_sleigh_by_default() {
        let mut g = Game::new(15, 0);
        g.start_run();
        g.barriers.push(Barrier { pos: g.sleigh.pos, w: 60.0, h: 200.0, landed: true, land_t: 0.0, flash: 0.0, jiggle: Jiggle::bouncy() });
        g.sleigh.invuln = 0.0;
        g.collide();
        assert_eq!(g.sleigh.hp, MAX_HP, "RAIN_BAR_HURTS_SLEIGH is {}", RAIN_BAR_HURTS_SLEIGH);
    }

    #[test]
    fn bars_fall_land_and_melt_away() {
        let mut g = Game::new(16, 0);
        g.start_run();
        g.boss = Boss { active: true, pos: V2::new(1000.0, 300.0), hp: 99, max_hp: 99, in_place: true, ..Boss::idle() };
        g.spawn_barrier();
        assert_eq!(g.barriers.len(), 1);
        let mut landed_seen = false;
        for _ in 0..(12 * 60) {
            g.update_barriers(1.0 / 60.0);
            landed_seen |= g.barriers.first().map_or(false, |b| b.landed);
            if g.barriers.is_empty() {
                break;
            }
        }
        assert!(landed_seen, "the bar should touch the snow");
        assert!(g.barriers.is_empty(), "and then melt away");
    }

    #[test]
    fn beating_the_boss_clears_the_bars() {
        let mut g = Game::new(17, 0);
        g.start_run();
        g.run_time = boss_after(0) + 0.1;
        g.update(0.016, &idle_input());
        g.boss.in_place = true;
        g.barriers.push(standing_bar(700.0));
        g.hit_boss(g.boss.max_hp, g.boss.pos);
        assert!(g.barriers.is_empty());
    }

    #[test]
    fn five_minute_autopilot_soak_stays_sane() {
        let mut g = Game::new(99, 0);
        g.start_run();
        let mut max_bullets = 0;
        for frame in 0..(5 * 60 * 60) {
            let inp = bot_input(&g);
            g.update(1.0 / 60.0, &inp);
            // immortal bot so we exercise the whole difficulty ramp and several bosses
            g.sleigh.hp = MAX_HP;
            g.sleigh.invuln = 0.5;
            g.events.clear();
            max_bullets = max_bullets.max(g.bullets.len());
            assert!(g.sleigh.pos.y.is_finite() && g.scroll.is_finite(), "NaN at frame {}", frame);
            assert!(g.houses.len() < 20 && g.gifts.len() < 40 && g.drones.len() < 60 && g.pickups.len() < 40, "entity leak at frame {}", frame);
            assert!(g.particles.len() <= MAX_PARTICLES && g.texts.len() < 200 && g.barriers.len() < 30, "barrier leak at frame {}", frame);
        }
        assert!(g.delivered >= 20, "autopilot should deliver plenty, got {}", g.delivered);
        assert!(g.level >= 2, "several bosses should have been defeated or at least spawned, level {}", g.level);
        assert!(max_bullets < 600, "bullets must stay bounded, peak {}", max_bullets);
        assert!(g.scroll <= MAX_SCROLL + 0.5);
    }
}
