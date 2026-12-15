//! Sleigh Ramp: all game rules live here, with no raylib, so they can be tested natively.
//! The raylib side (window, drawing, input, audio) lives in the `game` binary (src/main.rs).
pub mod brand;
pub mod config;
pub mod game;
pub mod jiggle;
pub mod projectile;
pub mod rng;
pub mod synth;
pub mod v2;
pub mod view;
