# Retirement Planner for macOS

Use the workspace Rust toolchain and Xcode command line tools on a Mac.
Run from the repository root with Cargo targeting the host.

```sh
./packaging/macos/package.sh
```

The script runs `cargo build --release --locked -p retirement-app`, renders
the icon with Swift and AppKit, then signs and verifies
`target/release/Retirement Planner.app`. The ad hoc signature is for local
use. Sharing a downloaded build requires separate Developer ID signing and
notarization for Gatekeeper.

To also copy the verified bundle to `~/Applications`, quit any running
copy and run `./packaging/macos/package.sh --install`. Both destinations
reject symlinks and existing bundles with a missing or different identifier.
The script leaves the app closed.

GPUI Kit 0.13.0 embeds its native icon assets in release builds. Its
`gpui-pre` backend enables `runtime_shaders`, so the executable includes
the Metal shader source. No external icon directory or `.metallib` is needed.
