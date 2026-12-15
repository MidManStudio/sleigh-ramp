//! Turns keyboard, mouse and touch into the game's `Input`.
//! Desktop: W/S or arrows to fly, Space/Enter/click to drop a gift, P or Esc to pause, M to mute.
//! Touch:   drag on the left to fly, tap the right side to drop a gift, buttons at the top right.
use moon_sleigh::game::{Input, Screen};
use moon_sleigh::v2::V2;
use moon_sleigh::view::{gift_zone_x, mute_rect, pause_rect, View};
use sola_raylib::prelude::*;

pub struct InputState {
    pub touch_mode: bool,
    prev_touches: u32,
    prev_gift: bool,
    prev_pause: bool,
    prev_mute: bool,
}

pub struct Gathered {
    pub input: Input,
    pub toggle_mute: bool,
}

impl InputState {
    pub fn new(touch_mode: bool) -> InputState {
        InputState { touch_mode, prev_touches: 0, prev_gift: false, prev_pause: false, prev_mute: false }
    }
}

pub fn gather(rl: &RaylibHandle, view: &View, st: &mut InputState, screen: Screen) -> Gathered {
    let mut inp = Input::default();
    let mut toggle_mute = rl.is_key_pressed(KeyboardKey::KEY_M);

    let up = rl.is_key_down(KeyboardKey::KEY_W) || rl.is_key_down(KeyboardKey::KEY_UP);
    let down = rl.is_key_down(KeyboardKey::KEY_S) || rl.is_key_down(KeyboardKey::KEY_DOWN);
    inp.move_y = (down as i32 - up as i32) as f32;
    let key_action = rl.is_key_pressed(KeyboardKey::KEY_SPACE) || rl.is_key_pressed(KeyboardKey::KEY_ENTER);
    inp.drop = key_action;
    inp.confirm = key_action;
    inp.pause = rl.is_key_pressed(KeyboardKey::KEY_P) || rl.is_key_pressed(KeyboardKey::KEY_ESCAPE);

    let vw = view.vw;
    if st.touch_mode {
        let n = rl.get_touch_point_count();
        let mut gift_now = false;
        let mut pause_now = false;
        let mut mute_now = false;
        let mut drag: Option<f32> = None;
        for i in 0..n {
            let p = rl.get_touch_position(i);
            let w = view.to_world(p.x, p.y);
            if pause_rect(vw).contains(w) {
                pause_now = true;
            } else if mute_rect(vw).contains(w) {
                mute_now = true;
            } else if w.x > gift_zone_x(vw) {
                gift_now = true;
            } else if drag.is_none() {
                drag = Some(w.y - 24.0);
            }
        }
        if screen == Screen::Playing {
            inp.target_y = drag;
        }
        inp.drop |= gift_now && !st.prev_gift;
        inp.pause |= pause_now && !st.prev_pause;
        toggle_mute |= mute_now && !st.prev_mute;
        inp.confirm |= n > 0 && st.prev_touches == 0 && !pause_now && !mute_now;
        st.prev_touches = n;
        st.prev_gift = gift_now;
        st.prev_pause = pause_now;
        st.prev_mute = mute_now;
    } else if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        let m = rl.get_mouse_position();
        let w: V2 = view.to_world(m.x, m.y);
        if pause_rect(vw).contains(w) {
            inp.pause = true;
        } else if mute_rect(vw).contains(w) {
            toggle_mute = true;
        } else {
            inp.drop = true;
            inp.confirm = true;
        }
    }
    Gathered { input: inp, toggle_mute }
}
