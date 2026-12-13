# Chloris

**Life emerging from mathematics.**

A procedural botanical terminal artwork written in Rust. Recursive plants grow, sway, glow, fade and regenerate among drifting spores. A one-dimensional soil model simulates nutrient diffusion, consumption and replenishment. Unicode Braille provides a 2 × 4 pixel grid per terminal cell, with true-color ANSI rendering.

## Build

Rust 1.100 is the intended target; the manifest declares Rust 1.85 as the minimum. Dependency compatibility and compilation have not been verified. On openSUSE Tumbleweed, install Rust and Cargo if needed (`sudo zypper install rust cargo`). Use a UTF-8 terminal with true-color and Braille font support.

```bash
cargo fmt
cargo check
cargo test
cargo build --release
```

## Run

```bash
./target/release/chloris
./target/release/chloris --palette moonlight
./target/release/chloris --palette emerald --fps 30
./target/release/chloris --seed 2026
./target/release/chloris --seasonal
./target/release/chloris --fullscreen
./target/release/chloris --frames 120
./target/release/chloris --help
```

Palettes: emerald, moonlight, autumn, abyss, winter. Seasonal mode cycles every 25 simulated seconds. The alternate terminal screen is always used; `--fullscreen` is an explicit alias for this behavior.

| Key | Action |
| --- | --- |
| q / Esc / Ctrl+C | Quit |
| Space | Pause or resume |
| p | Next palette |
| r | Reset using the original seed |
| s | Toggle seasonal mode |

## Design

The single source file separates random generation, color interpolation, Braille rendering, recursive branching, ecological state, configuration and terminal lifecycle. Fixed simulation steps make the seeded world reproducible for a given frame sequence. Terminal size affects rendering, not the underlying simulation. Frame rate is capped at 60; rendering dimensions are bounded. No elevated privileges are needed.

This is an artistic model, not a scientific ecological simulator. Plants regenerate in fixed positions; there is no independent reproduction or two-dimensional cellular automaton in this release. The nutrient model is one-dimensional. Normal exits and Rust unwinding restore the terminal; forced termination may require `reset`.

## License

GPL-3.0-only. See LICENSE.
