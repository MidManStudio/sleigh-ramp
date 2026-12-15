//! Plays the procedural sounds from `moon_sleigh::synth` through raylib's audio device.
//! Nothing here loads a file: the samples are rendered at start-up.
use moon_sleigh::game::Event;
use moon_sleigh::synth::{self, Sfx};
use sola_raylib::prelude::*;

pub struct AudioSystem {
    sounds: Vec<Sound<'static>>,
    music: Option<Sound<'static>>,
    pub muted: bool,
}

fn make(dev: &'static RaylibAudio, pcm: &[i16]) -> Option<Sound<'static>> {
    let wav = synth::wav_bytes(pcm);
    let wave = dev.new_wave_from_memory(".wav", &wav).ok()?;
    dev.new_sound_from_wave(&wave).ok()
}

impl AudioSystem {
    pub fn new() -> Option<AudioSystem> {
        let dev = RaylibAudio::init_audio_device().ok()?;
        // The sounds borrow the device; leaking it gives them a 'static lifetime for the game loop.
        let dev: &'static RaylibAudio = Box::leak(Box::new(dev));
        let mut sounds = Vec::new();
        for s in synth::ALL_SFX {
            sounds.push(make(dev, &synth::render(&synth::recipe(s), 7))?);
        }
        let music = make(dev, &synth::music_loop());
        if let Some(m) = &music {
            m.set_volume(0.30);
        }
        Some(AudioSystem { sounds, music, muted: false })
    }

    fn play(&self, s: Sfx, volume: f32) {
        if self.muted {
            return;
        }
        if let Some(i) = synth::ALL_SFX.iter().position(|x| *x == s) {
            let snd = &self.sounds[i];
            snd.set_volume(volume);
            snd.play();
        }
    }

    /// Call every frame: keeps the music looping, silences it when muted.
    pub fn tick(&self) {
        if let Some(m) = &self.music {
            if self.muted {
                if m.is_playing() {
                    m.stop();
                }
            } else if !m.is_playing() {
                m.play();
            }
        }
    }

    pub fn handle(&self, e: Event) {
        match e {
            Event::Start => self.play(Sfx::Start, 0.8),
            Event::Shoot => self.play(Sfx::Shoot, 0.22),
            Event::Drop => self.play(Sfx::Drop, 0.6),
            Event::Deliver => self.play(Sfx::Deliver, 0.9),
            Event::Miss => self.play(Sfx::Miss, 0.5),
            Event::PlayerHit => self.play(Sfx::Hit, 0.9),
            Event::Pickup => self.play(Sfx::Pickup, 0.8),
            Event::DroneDown => self.play(Sfx::DroneDown, 0.6),
            Event::BossHit => self.play(Sfx::BossHit, 0.4),
            Event::BossDown => self.play(Sfx::BossDown, 1.0),
            Event::BossEnter => self.play(Sfx::BossEnter, 0.9),
            Event::GameOver => self.play(Sfx::GameOver, 0.9),
        }
    }
}
