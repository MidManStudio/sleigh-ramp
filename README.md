# Sleigh Ramp

Santa's sleigh delivers the gift of crypto. A horizontal endless runner, built in **Rust + raylib**,
compiled to **WebAssembly**, hosted on **Cloudflare Pages**. Fan-made for the MoonPay prompt competition.

## How to play

- **Fly** up and down. Your candy-cane cannon fires on its own.
- Fly near a chimney: its **marker lights up gold**. Press the drop button and the gift steers into the chimney.
  The kid cheers and the logo pops above their head. Chain deliveries for a combo.
- Shoot the **fee drones**. They carry **power-ups** (snow fan, moon beam, seeker bauble, moon buddy, shield, extra life).
- Every so often **Mr. Overdraft**, a banker, shows up and fires fees, KYC forms and wire fees at you. Beat him to level up.

| | Desktop | Phone |
|---|---|---|
| Fly | W/S or Up/Down | drag on the left of the screen |
| Drop gift | Space, Enter or click | tap the right side |
| Pause | P or Esc | top-right button |
| Mute | M | top-right button |

## Project map

- `src/lib.rs` and its modules are **pure game rules, no raylib** (`game`, `projectile`, `jiggle`, `synth`, `view`): `cargo test --lib` runs them natively.
- `src/main.rs`, `render.rs`, `input.rs`, `audio.rs`, `platform.rs` are the raylib side.
- `src/brand.rs` holds the game name, boss name and text. `src/config.rs` holds tuning numbers.
- `assets/` holds the placeholder PNGs: see `docs/ART_GUIDE.md`.
- `web/index.html` is the page shell (responsive, loader, audio unlock).

## Build

CI does it all (`.github/workflows/deploy.yml`). To build by hand you need Rust, `rustup target add wasm32-unknown-emscripten`,
and **emsdk 5.0.6** (`source emsdk_env.sh`):

```sh
cargo build --release --target wasm32-unknown-emscripten
```

Then copy `web/index.html`, `web/_headers` and the built `.js`, `.wasm` and `.data` files from
`target/wasm32-unknown-emscripten/release/` (and `deps/`) into one folder and serve it.
