# K1

[![CI](https://github.com/iamkaf/k1/actions/workflows/ci.yml/badge.svg)](https://github.com/iamkaf/k1/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![Rust 1.97.1](https://img.shields.io/badge/rust-1.97.1-orange.svg)
![Targets: native + Wasm](https://img.shields.io/badge/targets-native%20%2B%20Wasm-654ff0.svg)

K1 is a small, learning-first Rust engine for making 2D retro games. The goal is to understand
the machinery instead of hiding it: one codebase, a native window, a browser canvas, and direct
access to the useful parts of `winit` and `wgpu`.

It is very early. Right now K1 opens a window or canvas, initializes the GPU, and clears the
screen to a suitably retro dark blue. There are no sprites, sounds, or game-facing API yet.

## Give it a spin

You will need [Rustup](https://rustup.rs/) and a working graphics driver. The included
`rust-toolchain.toml` selects the right Rust version and installs the native and Wasm tooling.

Run the native sandbox:

```bash
cargo run -p sandbox
```

For the browser build, install the pinned version of [Trunk](https://trunkrs.dev/) once:

```bash
cargo install trunk --locked --version 0.21.14
trunk --config apps/sandbox/Trunk.toml serve
```

Then visit <http://127.0.0.1:8080>. K1 prefers WebGPU and falls back to WebGL2 when the browser or
graphics stack needs it.

Linux may also need the development packages for its X11 or Wayland backend. On Windows, install
the MSVC build tools; on macOS, install the Xcode Command Line Tools.

## Handy commands

```bash
# Build an optimized browser bundle in dist/web
trunk --config apps/sandbox/Trunk.toml build --release

# Format, lint, and test
cargo fmt --all --check
cargo lint
cargo test-all

# Check both supported targets
cargo check-native
cargo check-web
```

The short Cargo commands are aliases defined in `.cargo/config.toml`.

## What's where?

- `crates/engine-core` is platform-independent engine logic. It currently contains the tested,
  bounded fixed-step clock.
- `crates/engine-runtime` handles the app lifecycle, GPU setup, surfaces, resizing, clearing, and
  the small amount of native/browser glue.
- `apps/sandbox` is the executable playground. It sets up logging and launches the runtime; its
  HTML file provides the browser canvas.

Browser-only code stays close to the platform boundary behind `cfg(target_arch = "wasm32")`, so
the core does not need to care whether it is running on a desktop or in a tab.

## If the blue screen refuses to appear

- In a browser, open developer tools and look for a Wasm panic or GPU adapter error.
- Check that `#game-canvas` exists and has a non-zero size.
- Try a current browser with WebGPU or WebGL2 enabled.
- On Linux, check that Vulkan or OpenGL works and that the required window-system libraries are
  installed.
- Run `trunk --config apps/sandbox/Trunk.toml config show` to inspect the effective web
  configuration.

K1 is available under the [MIT License](LICENSE).
