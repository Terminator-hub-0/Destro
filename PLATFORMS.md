# Platform targets

The core is standard Rust and is not Termux-specific.

## Targets

- Windows x86_64: CLI and CPU runtime target.
- Linux x86_64 / ARM64: CLI and CPU runtime target.
- macOS Intel / Apple Silicon: CLI and CPU runtime target.
- Android ARM64: Termux build target, subject to installed Rust target support.

## Build

```bash
rustup update
cargo test
cargo build --release
```

Install the relevant Rust target and linker/toolchain for cross-compilation.
GPU acceleration is not included. CUDA, Metal, Vulkan or platform-specific
accelerators should be implemented behind a backend abstraction in a later
release, not mixed into the model architecture.

## Android / Termux

```bash
pkg update
pkg install rust git
cargo test
cargo build --release
```

Phone RAM, thermals and battery limit training and long-context inference.
