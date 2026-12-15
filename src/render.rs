//! Everything that draws. Every sprite is an optional PNG under assets/: if a file is missing the
//! game draws a simple coloured stand-in instead, so art can be swapped in one file at a time.
use sleigh_ramp::brand;
use sleigh_ramp::config::*;
use sleigh_ramp::game::*;
use sleigh_ramp::jiggle::Pose;
use sleigh_ramp::projectile::{BulletKind, WeaponId};
use sleigh_ramp::v2::V2;
use sleigh_ramp::view::{mute_rect, pause_rect, View};
use sola_raylib::prelude::*;
use std::ffi::CString;

// ---- sprite list: the order here MUST match SPRITE_FILES -------------------------------------
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Sprite {
    MenuBg,
    Logo,
    Sleigh,
    Buddy,
    Boss,
    Child,
    Badge,
    Gift,
    HouseA,
    HouseB,
    HouseC,
    Marker,
    Drone,
    PickFan,
    PickBeam,
    PickHoming,
    PickBuddy,
    PickShield,
    PickHeart,
    BCandy,
    BSnow,
    BOrnament,
    BBeam,
    BBuddy,
    BFee,
    BForm,
    BBill,
    BOverdraft,
    BBar,
    BgSky,
    BgHills,
    BgSkyline,
}

/// Paths are relative to assets/. Replace any PNG with your own art (256x256 or 512x512 is ideal).
pub const SPRITE_FILES: [&str; 32] = [
    "ui/menu_bg.png",
    "ui/logo.png",
    "sprites/santa_sled.png",
    "sprites/moon_buddy.png",
    "sprites/boss.png",
    "sprites/child.png",
    "sprites/moonpay_badge.png",
    "sprites/gift.png",
    "sprites/house_a.png",
    "sprites/house_b.png",
    "sprites/house_c.png",
    "sprites/chimney_marker.png",
    "sprites/drone.png",
    "pickups/fan.png",
    "pickups/beam.png",
    "pickups/homing.png",
    "pickups/buddy.png",
    "pickups/shield.png",
    "pickups/heart.png",
    "projectiles/candy.png",
    "projectiles/snowball.png",
    "projectiles/ornament.png",
    "projectiles/moonbeam.png",
    "projectiles/buddy_shot.png",
    "projectiles/fee_coin.png",
    "projectiles/form.png",
    "projectiles/bill.png",
    "projectiles/overdraft.png",
    "projectiles/fee_bar.png",
    "backgrounds/sky.png",
    "backgrounds/hills.png",
    "backgrounds/skyline.png",
];

pub struct Assets {
    tex: Vec<Option<Texture2D>>,
}

impl Assets {
    pub fn load(rl: &mut RaylibHandle, thread: &RaylibThread) -> Assets {
        let mut tex = Vec::with_capacity(SPRITE_FILES.len());
        for f in SPRITE_FILES.iter() {
            let t = rl.load_texture(thread, &format!("assets/{}", f)).ok().map(|mut t| {
                // raylib loads textures with hard "nearest" sampling, which turns any sprite drawn smaller than
                // its PNG into jagged, crunchy edges. Mipmaps + trilinear sampling keep them smooth.
                if SPRITE_SMOOTHING {
                    let pot = |n: i32| n > 0 && (n & (n - 1)) == 0;
                    if pot(t.width) && pot(t.height) {
                        t.gen_texture_mipmaps();
                        t.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_TRILINEAR);
                    } else {
                        // Browsers cannot build mipmaps for images whose sides are not powers of two (256, 512, 1024...).
                        // Plain smooth sampling still beats raylib's hard-edged default, and it can never render black.
                        t.set_texture_filter(thread, TextureFilter::TEXTURE_FILTER_BILINEAR);
                    }
                }
                t
            });
            tex.push(t);
        }
        Assets { tex }
    }
    fn get(&self, s: Sprite) -> Option<&Texture2D> {
        self.tex[s as usize].as_ref()
    }
}

// ---- palette ----------------------------------------------------------------------------------
const BAR: Color = Color::new(12, 4, 30, 255);
const GOLD: Color = Color::new(255, 211, 90, 255);
const LAVENDER: Color = Color::new(206, 184, 255, 255);
const INK: Color = Color::new(30, 10, 70, 255);

fn hue(h: u8, a: u8) -> Color {
    match h % 5 {
        0 => Color::new(255, 211, 90, a),
        1 => Color::new(176, 106, 255, a),
        2 => Color::new(255, 255, 255, a),
        3 => Color::new(110, 231, 183, a),
        _ => Color::new(255, 120, 170, a),
    }
}

fn lerp_col(a: (u8, u8, u8), b: (u8, u8, u8), t: f32) -> Color {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t) as u8;
    Color::new(m(a.0, b.0), m(a.1, b.1), m(a.2, b.2), 255)
}

fn vec2(v: V2) -> Vector2 {
    Vector2::new(v.x, v.y)
}


// sola-raylib 6.4 takes f32 radii and thickness; these keep the call sites readable with whole numbers.
fn circle_i<D: RaylibDraw>(d: &mut D, x: i32, y: i32, r: i32, c: Color) {
    d.draw_circle(x, y, r as f32, c);
}
fn ring_i<D: RaylibDraw>(d: &mut D, x: i32, y: i32, r: i32, c: Color) {
    d.draw_circle_lines(x, y, r as f32, c);
}
fn circle_v_i<D: RaylibDraw>(d: &mut D, p: Vector2, r: i32, c: Color) {
    d.draw_circle_v(p, r as f32, c);
}
fn line_i<D: RaylibDraw>(d: &mut D, a: Vector2, b: Vector2, thick: i32, c: Color) {
    d.draw_line_ex(a, b, thick as f32, c);
}

// ---- text and sprite helpers ------------------------------------------------------------------
fn text_w(text: &str, size: i32) -> i32 {
    match CString::new(text) {
        Ok(c) => unsafe { sola_raylib::ffi::MeasureText(c.as_ptr(), size) },
        Err(_) => 0,
    }
}

fn text_c<D: RaylibDraw>(d: &mut D, text: &str, cx: f32, y: f32, size: i32, color: Color) {
    let w = text_w(text, size) as f32;
    d.draw_text(text, (cx - w * 0.5) as i32, y as i32, size, color);
}

fn text_shadow<D: RaylibDraw>(d: &mut D, text: &str, cx: f32, y: f32, size: i32, color: Color) {
    text_c(d, text, cx + 2.0, y + 3.0, size, Color::new(0, 0, 0, 150));
    text_c(d, text, cx, y, size, color);
}

fn text_l<D: RaylibDraw>(d: &mut D, text: &str, x: f32, y: f32, size: i32, color: Color) {
    d.draw_text(text, x as i32 + 2, y as i32 + 2, size, Color::new(0, 0, 0, 130));
    d.draw_text(text, x as i32, y as i32, size, color);
}

/// Draws the sprite centred on `c`, `w` units wide (height follows the PNG's shape), with squash/tilt from `pose`.
fn sprite<D: RaylibDraw>(d: &mut D, a: &Assets, s: Sprite, c: V2, w: f32, pose: Pose, flip: bool, tint: Color) -> bool {
    match a.get(s) {
        Some(t) => {
            let tw = t.width as f32;
            let th = t.height as f32;
            let dw = w * pose.sx;
            let dh = w * (th / tw) * pose.sy;
            let src = Rectangle::new(0.0, 0.0, if flip { -tw } else { tw }, th);
            let dst = Rectangle::new(c.x, c.y + pose.bob_y, dw, dh);
            d.draw_texture_pro(t, src, dst, Vector2::new(dw * 0.5, dh * 0.5), pose.rot_deg, tint);
            true
        }
        None => false,
    }
}

/// Sprite if the PNG exists, otherwise a labelled rounded tile.
fn sprite_or_tile<D: RaylibDraw>(d: &mut D, a: &Assets, s: Sprite, c: V2, w: f32, pose: Pose, tint: Color, fb: Color, label: &str) {
    if !sprite(d, a, s, c, w, pose, false, tint) {
        let ww = w * pose.sx;
        let hh = w * pose.sy;
        d.draw_rectangle_rounded(Rectangle::new(c.x - ww * 0.5, c.y + pose.bob_y - hh * 0.5, ww, hh), 0.3, 8, fb);
        text_c(d, label, c.x, c.y - 7.0, 14, Color::WHITE);
    }
}

fn idle_pose(t: f32, hz: f32, amp: f32) -> Pose {
    let w = (t * hz * std::f32::consts::TAU).sin();
    Pose { sx: 1.0 + w * amp, sy: 1.0 - w * amp, rot_deg: 0.0, bob_y: w * 6.0 }
}

fn bullet_sprite(k: BulletKind) -> (Sprite, Color, &'static str) {
    match k {
        BulletKind::Candy => (Sprite::BCandy, Color::new(255, 90, 110, 255), "candy"),
        BulletKind::Snowball => (Sprite::BSnow, Color::new(235, 240, 255, 255), "snow"),
        BulletKind::Ornament => (Sprite::BOrnament, Color::new(120, 220, 255, 255), "orn"),
        BulletKind::MoonBeam => (Sprite::BBeam, Color::new(190, 120, 255, 255), "beam"),
        BulletKind::BuddyShot => (Sprite::BBuddy, Color::new(255, 211, 90, 255), "buddy"),
        BulletKind::FeeCoin => (Sprite::BFee, Color::new(150, 150, 160, 255), "fee"),
        BulletKind::Form => (Sprite::BForm, Color::new(210, 200, 170, 255), "form"),
        BulletKind::Bill => (Sprite::BBill, Color::new(120, 170, 120, 255), "bill"),
        BulletKind::Overdraft => (Sprite::BOverdraft, Color::new(200, 50, 70, 255), "od"),
    }
}

fn pickup_sprite(k: PickupKind) -> (Sprite, Color, &'static str) {
    match k {
        PickupKind::Fan => (Sprite::PickFan, Color::new(120, 200, 255, 255), "FAN"),
        PickupKind::Beam => (Sprite::PickBeam, Color::new(176, 106, 255, 255), "BEAM"),
        PickupKind::Homing => (Sprite::PickHoming, Color::new(255, 140, 90, 255), "SEEK"),
        PickupKind::Buddy => (Sprite::PickBuddy, Color::new(255, 211, 90, 255), "BUDDY"),
        PickupKind::Shield => (Sprite::PickShield, Color::new(110, 231, 183, 255), "SHLD"),
        PickupKind::Heart => (Sprite::PickHeart, Color::new(255, 100, 140, 255), "LIFE"),
    }
}

// ---- background --------------------------------------------------------------------------------
fn tile_layer<D: RaylibDraw>(d: &mut D, a: &Assets, s: Sprite, offset: f32, bottom: f32, h: f32, vw: f32) -> bool {
    match a.get(s) {
        Some(t) => {
            let tw = h * t.width as f32 / t.height as f32;
            let mut x = -(offset % tw);
            let src = Rectangle::new(0.0, 0.0, t.width as f32, t.height as f32);
            while x < vw {
                d.draw_texture_pro(t, src, Rectangle::new(x, bottom - h, tw + 1.0, h), Vector2::new(0.0, 0.0), 0.0, Color::WHITE);
                x += tw;
            }
            true
        }
        None => false,
    }
}

fn draw_background<D: RaylibDraw>(d: &mut D, a: &Assets, time: f32, dist: f32, vw: f32) {
    // sky
    match a.get(Sprite::BgSky) {
        Some(t) => {
            let src = Rectangle::new(0.0, 0.0, t.width as f32, t.height as f32);
            d.draw_texture_pro(t, src, Rectangle::new(0.0, 0.0, vw, VIEW_H), Vector2::new(0.0, 0.0), 0.0, Color::WHITE);
        }
        None => {
            let bands = 14;
            for i in 0..bands {
                let t = i as f32 / (bands - 1) as f32;
                let y0 = (GROUND_Y * i as f32 / bands as f32) as i32;
                let y1 = (GROUND_Y * (i + 1) as f32 / bands as f32) as i32 + 1;
                d.draw_rectangle(0, y0, vw as i32, y1 - y0, lerp_col((14, 5, 40), (104, 44, 184), t * t));
            }
            for i in 0..70 {
                let fx = ((i * 7919 + 13) % 1000) as f32 / 1000.0;
                let fy = ((i * 104_729 + 7) % 1000) as f32 / 1000.0;
                let tw = 0.5 + 0.5 * (time * 1.5 + i as f32).sin();
                circle_i(d, (fx * vw) as i32, (fy * (GROUND_Y - 220.0) + 10.0) as i32, if i % 7 == 0 { 2 } else { 1 }, Color::new(255, 255, 255, (70.0 + 150.0 * tw) as u8));
            }
            let mx = (vw * 0.8) as i32;
            circle_i(d, mx, 150, 118, Color::new(176, 106, 255, 22));
            circle_i(d, mx, 150, 96, Color::new(176, 106, 255, 40));
            circle_i(d, mx, 150, 72, Color::new(214, 170, 255, 255));
            circle_i(d, mx + 22, 128, 26, Color::new(232, 205, 255, 255));
        }
    }
    // far skyline: legacy bank silhouettes drift slowly
    if !tile_layer(d, a, Sprite::BgSkyline, dist * 0.3, GROUND_Y, 280.0, vw) {
        let spacing = 560.0;
        let off = dist * 0.3;
        let first = (off / spacing).floor() as i32;
        let col = Color::new(46, 16, 104, 255);
        for k in first..first + (vw / spacing) as i32 + 3 {
            let x = k as f32 * spacing - off;
            if k.rem_euclid(2) == 0 {
                // bank: steps, columns, pediment
                d.draw_rectangle((x - 10.0) as i32, (GROUND_Y - 22.0) as i32, 220, 22, col);
                d.draw_rectangle(x as i32, (GROUND_Y - 112.0) as i32, 200, 90, col);
                d.draw_triangle(Vector2::new(x + 100.0, GROUND_Y - 170.0), Vector2::new(x - 10.0, GROUND_Y - 112.0), Vector2::new(x + 210.0, GROUND_Y - 112.0), col);
                for c in 0..6 {
                    d.draw_rectangle((x + 14.0 + c as f32 * 32.0) as i32, (GROUND_Y - 106.0) as i32, 10, 82, Color::new(70, 30, 140, 255));
                }
            } else {
                d.draw_rectangle((x + 40.0) as i32, (GROUND_Y - 240.0) as i32, 90, 240, col);
                d.draw_rectangle((x + 60.0) as i32, (GROUND_Y - 270.0) as i32, 50, 30, col);
            }
        }
    }
    // hills
    if !tile_layer(d, a, Sprite::BgHills, dist * 0.15, GROUND_Y + 10.0, 230.0, vw) {
        let spacing = 420.0;
        let off = dist * 0.15;
        let first = (off / spacing).floor() as i32;
        for k in first..first + (vw / spacing) as i32 + 3 {
            let x = k as f32 * spacing - off;
            d.draw_ellipse((x + 210.0) as i32, (GROUND_Y + 14.0) as i32, 290.0, 96.0 + k.rem_euclid(3) as f32 * 22.0, Color::new(86, 40, 160, 255));
        }
    }
    // snow
    d.draw_rectangle(0, GROUND_Y as i32, vw as i32, (VIEW_H - GROUND_Y) as i32 + 2, Color::new(236, 230, 255, 255));
    d.draw_rectangle(0, GROUND_Y as i32, vw as i32, 6, Color::new(255, 255, 255, 255));
    d.draw_rectangle(0, (GROUND_Y + 26.0) as i32, vw as i32, 2, Color::new(206, 196, 244, 255));
}

// ---- world objects ------------------------------------------------------------------------------
fn draw_house<D: RaylibDraw>(d: &mut D, a: &Assets, g: &Game, h: &House) {
    let roof = h.roof_y();
    let spr = match h.variant % 3 {
        0 => Sprite::HouseA,
        1 => Sprite::HouseB,
        _ => Sprite::HouseC,
    };
    match a.get(spr) {
        Some(t) => {
            let src = Rectangle::new(0.0, 0.0, t.width as f32, t.height as f32);
            // art is stretched to the house's random size, so keep house art simple and roomy
            d.draw_texture_pro(t, src, Rectangle::new(h.x, roof - 26.0, h.w, h.h + 26.0), Vector2::new(0.0, 0.0), 0.0, Color::WHITE);
        }
        None => {
            let body = match h.variant % 3 {
                0 => Color::new(98, 62, 170, 255),
                1 => Color::new(66, 96, 176, 255),
                _ => Color::new(158, 72, 136, 255),
            };
            d.draw_rectangle(h.x as i32, roof as i32, h.w as i32, h.h as i32, body);
            d.draw_triangle(Vector2::new(h.x + h.w * 0.5, roof - 34.0), Vector2::new(h.x - 14.0, roof), Vector2::new(h.x + h.w + 14.0, roof), Color::new(60, 34, 110, 255));
            d.draw_rectangle((h.x - 14.0) as i32, (roof - 6.0) as i32, (h.w + 28.0) as i32, 8, Color::new(250, 250, 255, 255));
            d.draw_rectangle((h.x + h.w * 0.12) as i32, (roof + 26.0) as i32, 38, 38, Color::new(255, 224, 140, 255));
            d.draw_rectangle((h.x + h.w * 0.62) as i32, (roof + h.h - 70.0) as i32, 34, 70, Color::new(40, 20, 80, 255));
        }
    }
    // chimney (always drawn by the game so the delivery target is exact)
    let m = h.mouth();
    d.draw_rectangle((m.x - 22.0) as i32, m.y as i32, 44, (roof - m.y) as i32 + 4, Color::new(132, 62, 70, 255));
    d.draw_rectangle((m.x - 22.0) as i32, (m.y + 14.0) as i32, 44, 3, Color::new(98, 44, 52, 255));
    d.draw_rectangle((m.x - 28.0) as i32, (m.y - 8.0) as i32, 56, 12, Color::new(255, 255, 255, 255));
    d.draw_ellipse(m.x as i32, (m.y - 2.0) as i32, 17.0, 5.0, Color::new(20, 8, 40, 255));

    // child at the window, with the sponsor badge floating above once a gift arrives
    let cpos = V2::new(h.x + h.w * 0.28, GROUND_Y - h.h * 0.42);
    sprite_or_tile(d, a, Sprite::Child, cpos, 74.0, h.child.pose(), Color::WHITE, Color::new(255, 190, 140, 255), "kid");
    if h.delivered {
        let bpos = V2::new(cpos.x, cpos.y - 66.0);
        let pose = h.badge.pose();
        if !sprite(d, a, Sprite::Badge, bpos, 58.0, pose, false, Color::WHITE) {
            let r = 24.0 * pose.sx;
            circle_i(d, bpos.x as i32, (bpos.y + pose.bob_y) as i32, r as i32, Color::new(125, 0, 255, 255));
            circle_i(d, (bpos.x + 8.0) as i32, (bpos.y - 7.0 + pose.bob_y) as i32, 6, Color::WHITE);
            circle_i(d, (bpos.x - 6.0) as i32, (bpos.y + 5.0 + pose.bob_y) as i32, 11, Color::WHITE);
        }
    }
    // delivery marker: lights up gold when a drop right now would go down this chimney
    if !h.delivered && m.x > -60.0 && m.x < g.view_w + 60.0 {
        let armed = g.drop_window(h).is_some();
        let pulse = 1.0 + 0.1 * (g.time * 7.0).sin();
        let col = if armed { GOLD } else { Color::new(200, 170, 255, 150) };
        let c = V2::new(m.x, m.y - 78.0);
        if !sprite(d, a, Sprite::Marker, c, 84.0 * pulse, Pose::IDENTITY, false, col) {
            ring_i(d, c.x as i32, c.y as i32, (30.0 * pulse) as i32, col);
            ring_i(d, c.x as i32, c.y as i32, (29.0 * pulse) as i32, col);
        }
        d.draw_triangle(Vector2::new(m.x, m.y - 36.0), Vector2::new(m.x + 13.0, m.y - 56.0), Vector2::new(m.x - 13.0, m.y - 56.0), col);
        if armed {
            text_c(d, "DROP!", m.x, m.y - 122.0, 22, GOLD);
        }
    }
}

fn draw_heart<D: RaylibDraw>(d: &mut D, x: f32, y: f32, on: bool) {
    let col = if on { Color::new(255, 90, 140, 255) } else { Color::new(255, 255, 255, 50) };
    circle_i(d, (x - 8.0) as i32, y as i32, 10, col);
    circle_i(d, (x + 8.0) as i32, y as i32, 10, col);
    d.draw_triangle(Vector2::new(x, y + 24.0), Vector2::new(x + 17.5, y + 3.0), Vector2::new(x - 17.5, y + 3.0), col);
}

fn draw_play_world<D: RaylibDraw>(d: &mut D, a: &Assets, g: &Game) {
    for h in &g.houses {
        if h.x + h.w > -40.0 && h.x < g.view_w + 40.0 {
            draw_house(d, a, g, h);
        }
    }
    for gf in &g.gifts {
        let mut pose = gf.jiggle.pose();
        pose.rot_deg += gf.rot;
        if !sprite(d, a, Sprite::Gift, gf.pos, 46.0, pose, false, Color::WHITE) {
            d.draw_rectangle((gf.pos.x - 18.0) as i32, (gf.pos.y - 18.0) as i32, 36, 36, Color::new(230, 60, 90, 255));
            d.draw_rectangle((gf.pos.x - 3.0) as i32, (gf.pos.y - 18.0) as i32, 6, 36, GOLD);
            d.draw_rectangle((gf.pos.x - 18.0) as i32, (gf.pos.y - 3.0) as i32, 36, 6, GOLD);
        }
    }
    for p in &g.pickups {
        circle_i(d, p.pos.x as i32, p.pos.y as i32, 54, Color::new(255, 255, 255, 30));
        let (s, fb, label) = pickup_sprite(p.kind);
        sprite_or_tile(d, a, s, p.pos, 84.0, p.jiggle.pose(), Color::WHITE, fb, label);
    }
    for dr in &g.drones {
        let tint = if dr.flash > 0.0 { Color::new(255, 170, 170, 255) } else { Color::WHITE };
        sprite_or_tile(d, a, Sprite::Drone, dr.pos, 96.0, dr.jiggle.pose(), tint, Color::new(120, 120, 140, 255), "FEES");
    }
    for b in &g.bullets {
        let (s, fb, label) = bullet_sprite(b.kind);
        let pose = Pose { rot_deg: b.rot, ..Pose::IDENTITY };
        if !sprite(d, a, s, b.pos, b.radius * 2.6, pose, false, Color::WHITE) {
            circle_i(d, b.pos.x as i32, b.pos.y as i32, b.radius as i32, fb);
            if b.owner == sleigh_ramp::projectile::Owner::Enemy {
                text_c(d, label, b.pos.x, b.pos.y - 6.0, 12, Color::WHITE);
            }
        }
    }
    // fee-rain bars: tall blockers that stop your shots
    for br in &g.barriers {
        let fade = if br.landed { ((RAIN_BAR_LAND_SECS - br.land_t) / 0.4).clamp(0.0, 1.0) } else { 1.0 };
        let alpha = (255.0 * fade) as u8;
        let pose = br.jiggle.pose();
        let w = br.w * pose.sx;
        let x = br.pos.x - w * 0.5;
        let y = br.pos.y - br.h * 0.5;
        let tint = if br.flash > 0.0 { Color::new(255, 235, 170, alpha) } else { Color::new(255, 255, 255, alpha) };
        match a.get(Sprite::BBar) {
            Some(t) => {
                let src = Rectangle::new(0.0, 0.0, t.width as f32, t.height as f32);
                d.draw_texture_pro(t, src, Rectangle::new(x, y, w, br.h), Vector2::new(0.0, 0.0), 0.0, tint);
            }
            None => {
                let body = if br.flash > 0.0 { Color::new(150, 156, 180, alpha) } else { Color::new(88, 92, 112, alpha) };
                d.draw_rectangle_rounded(Rectangle::new(x, y, w, br.h), 0.35, 6, body);
                let mut sy = y + 16.0;
                while sy < y + br.h - 24.0 {
                    d.draw_rectangle(x as i32, sy as i32, w as i32, 12, Color::new(255, 211, 90, alpha));
                    sy += 46.0;
                }
            }
        }
    }
    if g.boss.active {
        let tint = if g.boss.flash > 0.0 { Color::new(255, 190, 190, 255) } else { Color::WHITE };
        sprite_or_tile(d, a, Sprite::Boss, g.boss.pos, 270.0, g.boss.jiggle.pose(), tint, Color::new(70, 140, 80, 255), brand::BOSS_NAME);
    }
    // sleigh, shield and helper orb
    let s = &g.sleigh;
    let blink = s.invuln > 0.0 && ((g.time * 16.0) as i32) % 2 == 0;
    if !blink {
        sprite_or_tile(d, a, Sprite::Sleigh, s.pos, 190.0, s.jiggle.pose(), Color::WHITE, Color::new(200, 40, 60, 255), "SLEIGH");
    }
    if s.shield {
        circle_i(d, s.pos.x as i32, s.pos.y as i32, 88, Color::new(120, 220, 255, 50));
        ring_i(d, s.pos.x as i32, s.pos.y as i32, 88, Color::new(160, 235, 255, 220));
    }
    if s.buddy_time > 0.0 {
        let bp = s.buddy_pos(g.time);
        if !sprite(d, a, Sprite::Buddy, bp, 70.0, idle_pose(g.time, 1.6, 0.05), false, Color::WHITE) {
            circle_i(d, bp.x as i32, bp.y as i32, 28, Color::new(125, 0, 255, 255));
            circle_i(d, (bp.x + 9.0) as i32, (bp.y - 8.0) as i32, 7, Color::WHITE);
            circle_i(d, (bp.x - 6.0) as i32, (bp.y + 6.0) as i32, 12, Color::WHITE);
        }
    }
}

fn draw_fx<D: RaylibDraw>(d: &mut D, g: &Game) {
    for p in &g.particles {
        let a = (255.0 * (p.life / p.max_life).clamp(0.0, 1.0)) as u8;
        circle_v_i(d, vec2(p.pos), p.size as i32, hue(p.hue, a));
    }
    for t in &g.texts {
        let k = (t.life / t.max_life).clamp(0.0, 1.0);
        let a = (255.0 * k.min(0.5) * 2.0) as u8;
        let w = text_w(&t.text, 28) as f32;
        let x = (t.pos.x).clamp(w * 0.5 + 8.0, g.view_w - w * 0.5 - 8.0);
        text_c(d, &t.text, x + 2.0, t.pos.y + 2.0, 28, Color::new(0, 0, 0, a / 2));
        text_c(d, &t.text, x, t.pos.y, 28, hue(t.hue, a));
    }
}

// ---- HUD and screens -----------------------------------------------------------------------------
fn draw_buttons<D: RaylibDraw>(d: &mut D, vw: f32, muted: bool) {
    let p = pause_rect(vw);
    d.draw_rectangle_rounded(Rectangle::new(p.x, p.y, p.w, p.h), 0.3, 8, Color::new(30, 10, 70, 170));
    d.draw_rectangle((p.x + 20.0) as i32, (p.y + 18.0) as i32, 8, 28, Color::WHITE);
    d.draw_rectangle((p.x + 36.0) as i32, (p.y + 18.0) as i32, 8, 28, Color::WHITE);
    let m = mute_rect(vw);
    d.draw_rectangle_rounded(Rectangle::new(m.x, m.y, m.w, m.h), 0.3, 8, Color::new(30, 10, 70, 170));
    d.draw_rectangle((m.x + 16.0) as i32, (m.y + 24.0) as i32, 10, 16, Color::WHITE);
    d.draw_triangle(Vector2::new(m.x + 38.0, m.y + 14.0), Vector2::new(m.x + 24.0, m.y + 32.0), Vector2::new(m.x + 38.0, m.y + 50.0), Color::WHITE);
    if muted {
        line_i(d, Vector2::new(m.x + 12.0, m.y + 52.0), Vector2::new(m.x + 52.0, m.y + 12.0), 4, Color::new(255, 90, 120, 255));
    }
}

fn draw_hud<D: RaylibDraw>(d: &mut D, g: &Game, touch: bool, muted: bool) {
    let vw = g.view_w;
    for i in 0..MAX_HP {
        draw_heart(d, 40.0 + i as f32 * 44.0, 30.0, g.sleigh.hp > i);
    }
    text_l(d, &format!("SCORE {}", g.score), 24.0, 66.0, 34, Color::WHITE);
    text_l(d, &format!("BEST {}", g.hi_score.max(g.score)), 24.0, 106.0, 20, LAVENDER);
    if g.combo > 1 {
        text_l(d, &format!("COMBO x{}", g.combo), 24.0, 134.0, 26, GOLD);
    }
    // weapon and helper timers
    let mut y = VIEW_H - 120.0;
    if g.sleigh.weapon != WeaponId::Candy {
        let name = sleigh_ramp::projectile::weapon_def(g.sleigh.weapon).name;
        text_l(d, &format!("{} {:.0}s", name, g.sleigh.weapon_time.ceil()), 24.0, y, 22, Color::new(255, 255, 255, 255));
        y += 28.0;
    }
    if g.sleigh.buddy_time > 0.0 {
        text_l(d, &format!("MOON BUDDY {:.0}s", g.sleigh.buddy_time.ceil()), 24.0, y, 22, GOLD);
    }
    // boss bar
    if g.boss.active {
        let w = 420.0;
        let x = vw * 0.5 - w * 0.5;
        let frac = (g.boss.hp as f32 / g.boss.max_hp as f32).clamp(0.0, 1.0);
        text_shadow(d, brand::BOSS_NAME, vw * 0.5, 14.0, 24, Color::WHITE);
        d.draw_rectangle(x as i32, 46, w as i32, 18, Color::new(0, 0, 0, 150));
        d.draw_rectangle(x as i32 + 2, 48, ((w - 4.0) * frac) as i32, 14, Color::new(255, 90, 120, 255));
        d.draw_rectangle_lines(x as i32, 46, w as i32, 18, Color::WHITE);
    }
    if g.boss_banner > 0.0 && ((g.time * 6.0) as i32) % 2 == 0 {
        text_shadow(d, &format!("WARNING: {} INBOUND!", brand::BOSS_NAME), vw * 0.5, 120.0, 40, Color::new(255, 110, 130, 255));
    }
    draw_buttons(d, vw, muted);
    if touch {
        circle_i(d, (vw - 130.0) as i32, 560, 78, Color::new(255, 211, 90, 110));
        ring_i(d, (vw - 130.0) as i32, 560, 78, Color::new(255, 211, 90, 230));
        text_c(d, "GIFT", vw - 130.0, 546.0, 30, Color::WHITE);
    }
    if g.hint_t < 7.0 {
        let a = ((7.0 - g.hint_t).min(1.0) * 255.0) as u8;
        let msg = if touch { brand::HINT_TOUCH } else { brand::HINT_DESKTOP };
        text_c(d, msg, vw * 0.5, GROUND_Y + 30.0, 26, Color::new(INK.r, INK.g, INK.b, a));
    }
}

fn dim<D: RaylibDraw>(d: &mut D, vw: f32, a: u8) {
    d.draw_rectangle(0, 0, vw as i32, VIEW_H as i32, Color::new(10, 2, 30, a));
}

fn draw_menu<D: RaylibDraw>(d: &mut D, a: &Assets, g: &Game, touch: bool) {
    let vw = g.view_w;
    match a.get(Sprite::MenuBg) {
        Some(t) => {
            let src = Rectangle::new(0.0, 0.0, t.width as f32, t.height as f32);
            d.draw_texture_pro(t, src, Rectangle::new(0.0, 0.0, vw, VIEW_H), Vector2::new(0.0, 0.0), 0.0, Color::WHITE);
        }
        None => {
            draw_background(d, a, g.time, g.time * 60.0, vw);
            sprite_or_tile(d, a, Sprite::Sleigh, V2::new(vw * 0.27, 500.0), 280.0, g.sleigh.jiggle.pose(), Color::WHITE, Color::new(200, 40, 60, 255), "SLEIGH");
            sprite_or_tile(d, a, Sprite::Boss, V2::new(vw * 0.8, 470.0), 300.0, idle_pose(g.time, 0.5, 0.03), Color::WHITE, Color::new(70, 140, 80, 255), brand::BOSS_NAME);
        }
    }
    if !sprite(d, a, Sprite::Logo, V2::new(vw * 0.5, 190.0), 520.0, idle_pose(g.time, 0.6, 0.02), false, Color::WHITE) {
        text_shadow(d, brand::GAME_TITLE, vw * 0.5, 120.0, 100, GOLD);
        text_shadow(d, brand::TAGLINE, vw * 0.5, 232.0, 30, Color::WHITE);
    }
    if ((g.time * 2.0) as i32) % 2 == 0 {
        let msg = if touch { "TAP TO START" } else { "PRESS SPACE OR CLICK TO START" };
        text_shadow(d, msg, vw * 0.5, 330.0, 38, Color::WHITE);
    }
    if g.hi_score > 0 {
        text_shadow(d, &format!("BEST {}", g.hi_score), vw * 0.5, 392.0, 26, LAVENDER);
    }
    text_shadow(d, brand::FAN_NOTE, vw * 0.5, VIEW_H - 34.0, 18, Color::new(255, 255, 255, 210));
}

fn draw_game_over<D: RaylibDraw>(d: &mut D, g: &Game, touch: bool) {
    let vw = g.view_w;
    dim(d, vw, 170);
    text_shadow(d, "GAME OVER", vw * 0.5, 110.0, 84, Color::new(255, 110, 130, 255));
    text_shadow(d, &format!("SCORE {}", g.score), vw * 0.5, 224.0, 52, Color::WHITE);
    if g.new_record {
        text_shadow(d, "NEW RECORD!", vw * 0.5, 290.0, 34, GOLD);
    } else {
        text_shadow(d, &format!("BEST {}", g.hi_score), vw * 0.5, 290.0, 30, LAVENDER);
    }
    text_shadow(d, &format!("GIFTS DELIVERED {}   BEST COMBO x{}", g.delivered, g.best_combo), vw * 0.5, 352.0, 26, Color::WHITE);
    if g.over_t > 0.7 && ((g.time * 2.0) as i32) % 2 == 0 {
        text_shadow(d, if touch { "TAP TO PLAY AGAIN" } else { "PRESS SPACE OR CLICK TO PLAY AGAIN" }, vw * 0.5, 440.0, 34, Color::WHITE);
    }
}

// ---- entry point -------------------------------------------------------------------------------------
pub fn draw(rl: &mut RaylibHandle, thread: &RaylibThread, g: &Game, a: &Assets, v: &View, touch: bool, muted: bool) {
    let sw = rl.get_screen_width() as f32;
    let sh = rl.get_screen_height() as f32;
    let mut d = rl.begin_drawing(thread);
    d.clear_background(BAR);

    let k = g.shake * 14.0 * v.scale;
    let cam = Camera2D {
        offset: Vector2::new(v.ox + (g.time * 90.0).sin() * k, v.oy + (g.time * 77.0).cos() * k),
        target: Vector2::new(0.0, 0.0),
        rotation: 0.0,
        zoom: v.scale,
    };
    {
        let mut w = d.begin_mode2D(cam);
        let vw = g.view_w;
        match g.screen {
            Screen::Menu => draw_menu(&mut w, a, g, touch),
            _ => {
                draw_background(&mut w, a, g.time, g.dist, vw);
                draw_play_world(&mut w, a, g);
                draw_fx(&mut w, g);
                draw_hud(&mut w, g, touch, muted);
                if g.screen == Screen::Paused {
                    dim(&mut w, vw, 150);
                    text_shadow(&mut w, "PAUSED", vw * 0.5, 250.0, 84, Color::WHITE);
                    text_shadow(&mut w, if touch { "TAP TO RESUME" } else { "PRESS P OR CLICK TO RESUME" }, vw * 0.5, 350.0, 32, LAVENDER);
                }
                if g.screen == Screen::GameOver {
                    draw_game_over(&mut w, g, touch);
                }
            }
        }
        if v.portrait_hint(sw, sh) {
            w.draw_rectangle(0, 96, vw as i32, 44, Color::new(10, 2, 30, 200));
            text_c(&mut w, "Rotate your phone for a bigger view", vw * 0.5, 106.0, 24, Color::WHITE);
        }
    }
    // letterbox bars hide anything that is off-screen in world space
    let l = v.ox.ceil() as i32;
    let t = v.oy.ceil() as i32;
    if l > 0 {
        d.draw_rectangle(0, 0, l, sh as i32, BAR);
        d.draw_rectangle(sw as i32 - l, 0, l + 1, sh as i32, BAR);
    }
    if t > 0 {
        d.draw_rectangle(0, 0, sw as i32, t, BAR);
        d.draw_rectangle(0, sh as i32 - t, sw as i32, t + 1, BAR);
    }
}
