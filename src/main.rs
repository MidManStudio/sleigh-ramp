//! Sleigh Ramp: window, loop and wiring. The rules live in the library (src/lib.rs and friends).
mod audio;
mod input;
mod platform;
mod render;

use sleigh_ramp::brand;
use sleigh_ramp::game::Game;
use sleigh_ramp::view::View;
use sola_raylib::core::game_loop;

fn main() {
    let (mut rl, thread) = sola_raylib::init().size(1280, 720).title(brand::GAME_TITLE).resizable().vsync().build();
    rl.set_exit_key(None); // Esc pauses instead of quitting

    let assets = render::Assets::load(&mut rl, &thread);
    let mut audio = audio::AudioSystem::new();
    let mut game = Game::new(platform::random_seed(), platform::load_best());
    let mut st = input::InputState::new(platform::touch_capable());
    let mut saved_best = game.hi_score;
    let mut frame: u32 = 0;

    game_loop::run(rl, thread, 60, move |rl, thread| {
        frame = frame.wrapping_add(1);

        // On the web the canvas follows the browser window (rotation, address bar, resizing).
        if frame % 6 == 1 {
            if let Some((w, h)) = platform::viewport() {
                if w >= 200 && h >= 200 && (w != rl.get_screen_width() || h != rl.get_screen_height()) {
                    rl.set_window_size(w, h);
                }
            }
        }

        let view = View::compute(rl.get_screen_width() as f32, rl.get_screen_height() as f32);
        game.set_view(view.vw);

        let got = input::gather(rl, &view, &mut st, game.screen);
        if got.toggle_mute {
            if let Some(a) = audio.as_mut() {
                a.muted = !a.muted;
            }
        }
        game.update(rl.get_frame_time(), &got.input);

        match audio.as_ref() {
            Some(a) => {
                for e in game.events.drain(..) {
                    a.handle(e);
                }
                a.tick();
            }
            None => game.events.clear(),
        }

        if game.hi_score != saved_best {
            saved_best = game.hi_score;
            platform::save_best(saved_best);
        }

        let muted = audio.as_ref().map_or(true, |a| a.muted);
        render::draw(rl, thread, &game, &assets, &view, st.touch_mode, muted);
    });
}
