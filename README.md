# K1

K1 is a learning-first, low-level Rust foundation for 2D retro games. It targets
native desktop and modern browsers from the same runtime architecture, using winit for lifecycle
events and wgpu for WebGPU with a WebGL2-compatible fallback.

## Prerequisites

- [Rustup](https://rustup.rs/). `rust-toolchain.toml` automatically selects Rust 1.97.1 and
  installs rustfmt, Clippy, and `wasm32-unknown-unknown`.
- Trunk 0.21.14 for browser development: `cargo install trunk --locked --version 0.21.14`.
- Native window-system and graphics development libraries. Linux needs a working Vulkan or
  OpenGL driver and the development libraries for its X11 or Wayland backend; Windows needs the
  MSVC build tools; macOS needs the Xcode Command Line Tools.

## Commands

```bash
# Native
cargo run -p sandbox

# Browser development (then open http://127.0.0.1:8080)
trunk --config apps/sandbox/Trunk.toml serve

# Browser release bundle
trunk --config apps/sandbox/Trunk.toml build --release

# Quality checks
cargo fmt --all --check
cargo lint
cargo test-all
cargo check-web
```

## Architecture

- `engine-core` contains platform-independent engine logic. It currently owns the tested,
  bounded fixed-step clock.
- `engine-runtime` owns winit lifecycle handling, native/browser integration, asynchronous GPU
  setup, surface configuration, resizing, clear rendering, and runtime diagnostics.
- `sandbox` selects target-appropriate logging and launches the runtime. Its HTML owns the web
  canvas, while Trunk supplies generated Wasm loading glue.

The current project opens a GPU surface and continuously clears it to a dark blue color. It does
not render sprites and intentionally does not yet expose a general game API.

## Troubleshooting

- Open browser developer tools to inspect Wasm panics and adapter errors.
- Confirm `#game-canvas` exists and has a non-zero rendered size.
- Try a current WebGPU-capable browser. The wgpu build also enables its WebGL2 fallback.
- On Linux, verify the Vulkan/OpenGL driver and window-system development libraries.
- Never use `pollster` on the Wasm target; browser initialization must remain non-blocking.
- Inspect the effective web configuration with
  `trunk --config apps/sandbox/Trunk.toml config show`.

## Deferred roadmap

The next milestones, none of which are implemented yet, are: a first WGSL triangle pipeline, a
textured quad, fixed-resolution integer-scaled presentation, sprite batching, input mapping, asset
loading, and finally one complete tiny game. The full rationale is in
[`codex-rust-wasm-retro-engine-bootstrap-plan.md`](codex-rust-wasm-retro-engine-bootstrap-plan.md).
