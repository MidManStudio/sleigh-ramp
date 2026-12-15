//! Tiny procedural sound maker, in the spirit of the Tower of Babylon synth: every sound is a
//! short recipe of layers (oscillator or noise, pitch glide, envelope, low-pass) rendered once at
//! start-up into 16-bit mono samples. No audio files to ship, and the same recipe always sounds the same.
use std::f32::consts::TAU;

pub const RATE: u32 = 22_050;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Osc {
    Sine,
    Square,
    Saw,
    Tri,
    Noise,
}

#[derive(Copy, Clone, Debug)]
pub struct Layer {
    pub osc: Osc,
    pub f0: f32,
    pub f1: f32,
    pub level: f32,
    pub delay: f32,
    pub attack: f32,
    /// seconds for the level to fall to 1/e after the attack
    pub decay: f32,
    pub length: f32,
    /// low-pass cutoff in Hz, 0 = off
    pub lp: f32,
}

const fn l(osc: Osc, f0: f32, f1: f32, level: f32, delay: f32, attack: f32, decay: f32, length: f32, lp: f32) -> Layer {
    Layer { osc, f0, f1, level, delay, attack, decay, length, lp }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Sfx {
    Shoot,
    Drop,
    Deliver,
    Miss,
    Hit,
    Pickup,
    DroneDown,
    BossHit,
    BossDown,
    BossEnter,
    GameOver,
    Start,
}

pub const ALL_SFX: [Sfx; 12] = [
    Sfx::Shoot, Sfx::Drop, Sfx::Deliver, Sfx::Miss, Sfx::Hit, Sfx::Pickup,
    Sfx::DroneDown, Sfx::BossHit, Sfx::BossDown, Sfx::BossEnter, Sfx::GameOver, Sfx::Start,
];

pub fn recipe(s: Sfx) -> Vec<Layer> {
    use Osc::*;
    match s {
        Sfx::Shoot => vec![l(Square, 900.0, 380.0, 0.35, 0.0, 0.002, 0.04, 0.12, 3500.0)],
        Sfx::Drop => vec![l(Sine, 700.0, 300.0, 0.5, 0.0, 0.004, 0.10, 0.25, 0.0)],
        Sfx::Deliver => vec![
            l(Sine, 523.0, 523.0, 0.45, 0.00, 0.004, 0.10, 0.30, 0.0),
            l(Sine, 659.0, 659.0, 0.45, 0.07, 0.004, 0.10, 0.30, 0.0),
            l(Sine, 784.0, 784.0, 0.45, 0.14, 0.004, 0.10, 0.30, 0.0),
            l(Tri, 1047.0, 1047.0, 0.5, 0.21, 0.004, 0.22, 0.60, 0.0),
        ],
        Sfx::Miss => vec![l(Saw, 220.0, 110.0, 0.4, 0.0, 0.004, 0.12, 0.30, 1800.0)],
        Sfx::Hit => vec![
            l(Noise, 0.0, 0.0, 0.7, 0.0, 0.001, 0.07, 0.25, 2500.0),
            l(Saw, 180.0, 60.0, 0.5, 0.0, 0.002, 0.10, 0.30, 1200.0),
        ],
        Sfx::Pickup => vec![
            l(Tri, 600.0, 900.0, 0.45, 0.0, 0.003, 0.08, 0.2, 0.0),
            l(Tri, 900.0, 1400.0, 0.45, 0.08, 0.003, 0.12, 0.3, 0.0),
        ],
        Sfx::DroneDown => vec![
            l(Noise, 0.0, 0.0, 0.5, 0.0, 0.001, 0.05, 0.18, 3000.0),
            l(Square, 400.0, 120.0, 0.3, 0.0, 0.002, 0.07, 0.2, 2000.0),
        ],
        Sfx::BossHit => vec![
            l(Square, 150.0, 90.0, 0.5, 0.0, 0.002, 0.06, 0.18, 1500.0),
            l(Noise, 0.0, 0.0, 0.4, 0.0, 0.001, 0.04, 0.12, 2000.0),
        ],
        Sfx::BossDown => vec![
            l(Saw, 440.0, 55.0, 0.55, 0.0, 0.005, 0.5, 1.4, 2500.0),
            l(Noise, 0.0, 0.0, 0.5, 0.0, 0.002, 0.3, 1.0, 1800.0),
            l(Tri, 523.0, 523.0, 0.4, 0.6, 0.004, 0.2, 0.6, 0.0),
            l(Tri, 784.0, 784.0, 0.4, 0.8, 0.004, 0.3, 0.9, 0.0),
        ],
        Sfx::BossEnter => vec![
            l(Saw, 80.0, 60.0, 0.5, 0.0, 0.05, 0.4, 1.2, 600.0),
            l(Square, 160.0, 120.0, 0.25, 0.3, 0.05, 0.3, 0.9, 500.0),
        ],
        Sfx::GameOver => vec![
            l(Tri, 440.0, 440.0, 0.5, 0.0, 0.01, 0.2, 0.5, 0.0),
            l(Tri, 392.0, 392.0, 0.5, 0.3, 0.01, 0.2, 0.5, 0.0),
            l(Tri, 330.0, 330.0, 0.5, 0.6, 0.01, 0.3, 0.8, 0.0),
            l(Tri, 262.0, 262.0, 0.5, 0.95, 0.01, 0.5, 1.4, 0.0),
        ],
        Sfx::Start => vec![
            l(Tri, 392.0, 392.0, 0.45, 0.0, 0.004, 0.1, 0.3, 0.0),
            l(Tri, 523.0, 523.0, 0.45, 0.1, 0.004, 0.1, 0.3, 0.0),
            l(Tri, 659.0, 659.0, 0.45, 0.2, 0.004, 0.2, 0.6, 0.0),
        ],
    }
}

fn osc_sample(osc: Osc, phase: f32, noise: &mut u32) -> f32 {
    match osc {
        Osc::Sine => (phase * TAU).sin(),
        Osc::Square => {
            if phase < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Osc::Saw => phase * 2.0 - 1.0,
        Osc::Tri => 1.0 - 4.0 * (phase - 0.5).abs(),
        Osc::Noise => {
            *noise ^= *noise << 13;
            *noise ^= *noise >> 17;
            *noise ^= *noise << 5;
            (*noise >> 8) as f32 / 8_388_608.0 - 1.0
        }
    }
}

/// Render layers into mono 16-bit samples. Never clips (scaled down to 0.9 if the layers add up too loud).
pub fn render(layers: &[Layer], seed: u32) -> Vec<i16> {
    let end = layers.iter().map(|l| l.delay + l.length).fold(0.05_f32, f32::max).min(4.0);
    let total = (end * RATE as f32) as usize + 1;
    let mut mix = vec![0.0_f32; total];
    for (li, ly) in layers.iter().enumerate() {
        let start = (ly.delay * RATE as f32) as usize;
        let n = ((ly.length * RATE as f32) as usize).min(total.saturating_sub(start));
        let mut phase = 0.0_f32;
        let mut noise = seed.wrapping_mul(2_654_435_761).wrapping_add(li as u32 * 40_503) | 1;
        let mut y = 0.0_f32;
        let a = if ly.lp > 0.0 { 1.0 - (-TAU * ly.lp / RATE as f32).exp() } else { 1.0 };
        for i in 0..n {
            let t = i as f32 / RATE as f32;
            let k = if ly.length > 0.0 { i as f32 / n.max(1) as f32 } else { 0.0 };
            let f = ly.f0 + (ly.f1 - ly.f0) * k;
            phase = (phase + f / RATE as f32).fract();
            let env = if t < ly.attack { t / ly.attack.max(1e-4) } else { (-(t - ly.attack) / ly.decay.max(1e-4)).exp() };
            let x = osc_sample(ly.osc, phase, &mut noise) * env * ly.level;
            y += a * (x - y);
            mix[start + i] += y;
        }
    }
    let peak = mix.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    let scale = if peak > 0.9 { 0.9 / peak } else { 1.0 };
    mix.iter().map(|v| (v * scale * 32_767.0) as i16).collect()
}

/// A short, original, looping tune: a plucked arpeggio over four bass notes, 6.4 seconds.
pub fn music_loop() -> Vec<i16> {
    const STEP: f32 = 0.2;
    // C major pentatonic-ish arpeggio, 32 eighth notes
    let melody: [f32; 16] = [
        523.25, 659.25, 783.99, 659.25, 440.0, 523.25, 659.25, 523.25,
        349.23, 440.0, 523.25, 440.0, 392.0, 493.88, 587.33, 493.88,
    ];
    let bass: [f32; 4] = [130.81, 110.0, 87.31, 98.0];
    let total = (32.0 * STEP * RATE as f32) as usize;
    let mut mix = vec![0.0_f32; total];
    let mut add_note = |freq: f32, at: f32, len: f32, level: f32, tri: bool| {
        let s0 = (at * RATE as f32) as usize;
        let n = (len * RATE as f32) as usize;
        let mut phase = 0.0_f32;
        for i in 0..n {
            let idx = (s0 + i) % total; // wrap the tail so the loop is seamless
            phase = (phase + freq / RATE as f32).fract();
            let t = i as f32 / RATE as f32;
            let env = (-t / 0.16).exp() * (t / 0.004).min(1.0);
            let w = if tri { 1.0 - 4.0 * (phase - 0.5).abs() } else { (phase * TAU).sin() };
            mix[idx] += w * env * level;
        }
    };
    for step in 0..32 {
        let at = step as f32 * STEP;
        add_note(melody[step % 16], at, 0.5, 0.16, false);
        if step % 8 == 0 {
            add_note(bass[(step / 8) % 4], at, 1.4, 0.22, true);
        }
    }
    let peak = mix.iter().fold(0.0_f32, |m, v| m.max(v.abs())).max(1e-3);
    let scale = (0.8 / peak).min(1.0);
    mix.iter().map(|v| (v * scale * 32_767.0) as i16).collect()
}

/// Wrap samples in a minimal WAV file so raylib can load them from memory.
pub fn wav_bytes(samples: &[i16]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&RATE.to_le_bytes());
    b.extend_from_slice(&(RATE * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sfx_renders_audible_and_not_clipped() {
        for s in ALL_SFX {
            let pcm = render(&recipe(s), 7);
            assert!(pcm.len() > 100, "{:?} too short", s);
            let peak = pcm.iter().map(|v| (*v as i32).abs()).max().unwrap();
            assert!(peak > 2000, "{:?} is silent (peak {})", s, peak);
            assert!(peak <= 32_767 * 9 / 10 + 5, "{:?} clips (peak {})", s, peak);
        }
    }

    #[test]
    fn same_recipe_same_samples() {
        assert_eq!(render(&recipe(Sfx::Hit), 3), render(&recipe(Sfx::Hit), 3));
        assert_ne!(render(&recipe(Sfx::Hit), 3), render(&recipe(Sfx::Hit), 4));
    }

    #[test]
    fn wav_header_is_valid() {
        let w = wav_bytes(&[1, 2, 3, 4]);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 8);
        assert_eq!(u32::from_le_bytes([w[40], w[41], w[42], w[43]]), 8);
    }

    #[test]
    fn music_loop_has_expected_length() {
        let m = music_loop();
        assert_eq!(m.len(), (32.0 * 0.2 * RATE as f32) as usize);
        assert!(m.iter().any(|v| v.abs() > 1000));
    }
}
