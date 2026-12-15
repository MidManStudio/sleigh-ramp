//! Projectiles and fire patterns, modelled on the ProjectileSystem package idea:
//! a weapon is DATA (a `WeaponDef`), a pattern turns one trigger pull into several bullets,
//! and bullets are dumb movers (straight, sine wave, homing). Add a weapon by adding a table row.
use crate::config::CANDY_SPIN_DEG_PER_SEC;
use crate::v2::V2;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Owner {
    Player,
    Enemy,
}

/// Bullet look. The renderer maps each kind to a placeholder PNG in assets/proj/.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum BulletKind {
    Candy,
    Snowball,
    Ornament,
    MoonBeam,
    BuddyShot,
    FeeCoin,
    Form,
    Bill,
    Overdraft,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Pattern {
    Single,
    Fan3,
    Fan5,
    Sine,
    Aimed,
    Ring8,
    Rain,
}

#[derive(Copy, Clone, Debug)]
pub struct WeaponDef {
    pub name: &'static str,
    pub kind: BulletKind,
    pub pattern: Pattern,
    pub cooldown: f32,
    pub speed: f32,
    pub damage: i32,
    pub radius: f32,
    /// How many extra targets a bullet may go through before it stops.
    pub pierce: u8,
    /// Turn rate toward the nearest enemy (0 = flies straight).
    pub homing: f32,
}

// ---- player weapons --------------------------------------------------------------------------
pub const W_CANDY: WeaponDef = WeaponDef { name: "CANDY CANE", kind: BulletKind::Candy, pattern: Pattern::Single, cooldown: 0.28, speed: 900.0, damage: 1, radius: 12.0, pierce: 0, homing: 0.0 };
pub const W_FAN: WeaponDef = WeaponDef { name: "SNOW FAN", kind: BulletKind::Snowball, pattern: Pattern::Fan3, cooldown: 0.34, speed: 820.0, damage: 1, radius: 11.0, pierce: 0, homing: 0.0 };
pub const W_BEAM: WeaponDef = WeaponDef { name: "MOON BEAM", kind: BulletKind::MoonBeam, pattern: Pattern::Single, cooldown: 0.18, speed: 1250.0, damage: 1, radius: 14.0, pierce: 3, homing: 0.0 };
pub const W_HOMING: WeaponDef = WeaponDef { name: "SEEKER BAUBLE", kind: BulletKind::Ornament, pattern: Pattern::Single, cooldown: 0.32, speed: 700.0, damage: 2, radius: 14.0, pierce: 0, homing: 3.2 };
pub const W_BUDDY: WeaponDef = WeaponDef { name: "MOON BUDDY", kind: BulletKind::BuddyShot, pattern: Pattern::Single, cooldown: 0.55, speed: 760.0, damage: 1, radius: 10.0, pierce: 0, homing: 5.0 };

// ---- enemy weapons ---------------------------------------------------------------------------
pub const E_DRONE: WeaponDef = WeaponDef { name: "FEE SHOT", kind: BulletKind::FeeCoin, pattern: Pattern::Aimed, cooldown: 2.0, speed: 330.0, damage: 1, radius: 12.0, pierce: 0, homing: 0.0 };
pub const E_FEES: WeaponDef = WeaponDef { name: "FEE FAN", kind: BulletKind::FeeCoin, pattern: Pattern::Fan3, cooldown: 1.1, speed: 360.0, damage: 1, radius: 16.0, pierce: 0, homing: 0.0 };
pub const E_FORMS: WeaponDef = WeaponDef { name: "KYC FORMS", kind: BulletKind::Form, pattern: Pattern::Sine, cooldown: 0.6, speed: 340.0, damage: 1, radius: 18.0, pierce: 0, homing: 0.0 };
pub const E_BILLS: WeaponDef = WeaponDef { name: "WIRE FEES", kind: BulletKind::Bill, pattern: Pattern::Aimed, cooldown: 0.9, speed: 420.0, damage: 1, radius: 18.0, pierce: 0, homing: 0.0 };
pub const E_RAIN: WeaponDef = WeaponDef { name: "FEE RAIN", kind: BulletKind::FeeCoin, pattern: Pattern::Rain, cooldown: 0.35, speed: 380.0, damage: 1, radius: 14.0, pierce: 0, homing: 0.0 };
pub const E_RING: WeaponDef = WeaponDef { name: "OVERDRAFT", kind: BulletKind::Overdraft, pattern: Pattern::Ring8, cooldown: 1.8, speed: 280.0, damage: 1, radius: 20.0, pierce: 0, homing: 0.0 };

/// What the player is holding. Power-ups swap this for a while.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WeaponId {
    Candy,
    Fan,
    Beam,
    Homing,
}

pub fn weapon_def(id: WeaponId) -> &'static WeaponDef {
    match id {
        WeaponId::Candy => &W_CANDY,
        WeaponId::Fan => &W_FAN,
        WeaponId::Beam => &W_BEAM,
        WeaponId::Homing => &W_HOMING,
    }
}

#[derive(Clone, Debug)]
pub struct Bullet {
    pub pos: V2,
    pub vel: V2,
    pub radius: f32,
    pub kind: BulletKind,
    pub owner: Owner,
    pub damage: i32,
    pub pierce: u8,
    pub homing: f32,
    pub age: f32,
    pub dead: bool,
    pub rot: f32,
    wave_amp: f32,
    wave_hz: f32,
    base_y: f32,
    hit_ids: [u32; 4],
    hit_n: u8,
}

impl Bullet {
    pub fn new(def: &WeaponDef, pos: V2, vel: V2, owner: Owner) -> Bullet {
        Bullet {
            pos,
            vel,
            radius: def.radius,
            kind: def.kind,
            owner,
            damage: def.damage,
            pierce: def.pierce,
            homing: def.homing,
            age: 0.0,
            dead: false,
            rot: 0.0,
            wave_amp: 0.0,
            wave_hz: 0.0,
            base_y: pos.y,
            hit_ids: [0; 4],
            hit_n: 0,
        }
    }

    pub fn already_hit(&self, id: u32) -> bool {
        self.hit_ids[..self.hit_n as usize].contains(&id)
    }

    /// Call when this bullet connects with target `id`. Kills the bullet once its pierce is used up.
    pub fn register_hit(&mut self, id: u32) {
        if (self.hit_n as usize) < self.hit_ids.len() {
            self.hit_ids[self.hit_n as usize] = id;
            self.hit_n += 1;
        }
        if self.pierce == 0 {
            self.dead = true;
        } else {
            self.pierce -= 1;
        }
    }

    /// Move one step. `target` is the nearest enemy for homing bullets. Dies when far off screen.
    pub fn update(&mut self, dt: f32, target: Option<V2>, view_w: f32) {
        self.age += dt;
        if self.homing > 0.0 {
            if let Some(t) = target {
                let speed = self.vel.len();
                let want = (t - self.pos).norm();
                let cur = self.vel.norm();
                let k = (self.homing * dt).min(1.0);
                let steer = V2::new(cur.x + (want.x - cur.x) * k, cur.y + (want.y - cur.y) * k).norm();
                self.vel = steer * speed;
            }
        }
        self.pos.x += self.vel.x * dt;
        if self.wave_amp > 0.0 {
            self.base_y += self.vel.y * dt;
            self.pos.y = self.base_y + (self.age * self.wave_hz * std::f32::consts::TAU).sin() * self.wave_amp;
        } else {
            self.pos.y += self.vel.y * dt;
        }
        self.rot = if self.kind == BulletKind::Candy && self.owner == Owner::Player && CANDY_SPIN_DEG_PER_SEC != 0.0 {
            // the default bullet tumbles through the air instead of pointing along its path
            self.age * CANDY_SPIN_DEG_PER_SEC
        } else if self.vel.x < 0.0 || self.owner == Owner::Enemy { self.age * 220.0 } else { self.vel.y.atan2(self.vel.x).to_degrees() };
        if self.pos.x < -120.0 || self.pos.x > view_w + 160.0 || self.pos.y < -160.0 || self.pos.y > 900.0 || self.age > 8.0 {
            self.dead = true;
        }
    }
}

/// One trigger pull: turn a weapon into bullets. `aim` need not be normalised.
pub fn fire(def: &WeaponDef, origin: V2, aim: V2, owner: Owner, out: &mut Vec<Bullet>) {
    let dir = aim.norm();
    let angles: &[f32] = match def.pattern {
        Pattern::Single | Pattern::Aimed | Pattern::Rain | Pattern::Sine => &[0.0],
        Pattern::Fan3 => &[-0.21, 0.0, 0.21],
        Pattern::Fan5 => &[-0.42, -0.21, 0.0, 0.21, 0.42],
        Pattern::Ring8 => &[0.0, 0.7854, 1.5708, 2.3562, 3.1416, 3.9270, 4.7124, 5.4978],
    };
    for &a in angles {
        let mut b = Bullet::new(def, origin, dir.rot(a) * def.speed, owner);
        if def.pattern == Pattern::Sine {
            b.wave_amp = 46.0;
            b.wave_hz = 2.2;
        }
        out.push(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_make_the_right_number_of_bullets() {
        let mut out = Vec::new();
        fire(&W_CANDY, V2::ZERO, V2::new(1.0, 0.0), Owner::Player, &mut out);
        assert_eq!(out.len(), 1);
        out.clear();
        fire(&W_FAN, V2::ZERO, V2::new(1.0, 0.0), Owner::Player, &mut out);
        assert_eq!(out.len(), 3);
        out.clear();
        fire(&E_RING, V2::ZERO, V2::new(1.0, 0.0), Owner::Enemy, &mut out);
        assert_eq!(out.len(), 8);
        for b in &out {
            assert!((b.vel.len() - E_RING.speed).abs() < 1.0);
        }
    }

    #[test]
    fn pierce_passes_through_then_stops() {
        let mut b = Bullet::new(&W_BEAM, V2::ZERO, V2::new(100.0, 0.0), Owner::Player);
        b.register_hit(1);
        b.register_hit(2);
        b.register_hit(3);
        assert!(!b.dead);
        assert!(b.already_hit(2));
        b.register_hit(4);
        assert!(b.dead);
    }

    #[test]
    fn homing_turns_toward_target_and_keeps_speed() {
        let mut b = Bullet::new(&W_HOMING, V2::new(0.0, 0.0), V2::new(700.0, 0.0), Owner::Player);
        for _ in 0..30 {
            b.update(1.0 / 60.0, Some(V2::new(300.0, 300.0)), 1280.0);
        }
        assert!(b.vel.y > 100.0, "should curve down toward the target");
        assert!((b.vel.len() - 700.0).abs() < 5.0);
    }

    #[test]
    fn leaving_the_screen_kills_the_bullet() {
        let mut b = Bullet::new(&W_CANDY, V2::new(1200.0, 100.0), V2::new(900.0, 0.0), Owner::Player);
        for _ in 0..60 {
            b.update(1.0 / 60.0, None, 1280.0);
        }
        assert!(b.dead);
    }
}
