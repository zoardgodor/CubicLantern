# CubicLantern Rust port

This workspace contains the Rust core, shared desktop UI, and separate Linux
and Windows entry-point crates.

## Build

From the repository root:

```sh
cargo test --manifest-path rust/Cargo.toml --workspace
cargo build --manifest-path rust/Cargo.toml --release -p cubiclantern-linux
```

Linux builds that include tray support require GTK 3 and Ayatana AppIndicator
development libraries (for Debian/Ubuntu: `libgtk-3-dev` and
`libayatana-appindicator3-dev`).

The Linux binary is written to `rust/target/release/CubicLantern`.

To cross-build the Windows executable from Linux, install the
`x86_64-pc-windows-gnu` Rust target and MinGW-w64, then run:

```sh
CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=x86_64-w64-mingw32-gcc \
  cargo build --manifest-path rust/Cargo.toml --release \
  -p cubiclantern-windows --target x86_64-pc-windows-gnu
```

The Windows executable is written to
`rust/target/x86_64-pc-windows-gnu/release/CubicLantern.exe`.

## Port status

The Rust application includes the minimize-to-tray setting, tray restore/exit,
server shutdown confirmation, and the world/player/server-management workflows
from the existing applications. The workspace tests pass and both platform
release binaries build. Full feature parity still needs interactive testing on
Windows and Linux before treating the Rust application as a verified
replacement.
