# Contributing to OpenVideo

Use the [Windows build instructions](README.md#build-on-windows). Keep changes focused, include tests and describe any new runtime or network requirements.

```powershell
. ./build.ps1
cargo fmt --check
cargo test --release
```

The optional integration test requires the [generated benchmark MP4](benchmarks/README.md#reproduce). Once it exists, run `cargo test --release -- --include-ignored`. Use a clip you can share when reporting a bug. Remove private names and paths from screenshots and logs.

For user interface changes, test narrow windows, fullscreen, keyboard navigation and a paused video. For performance claims, include the baseline, number of trials, hardware and raw readings. Use the same input and sampling window for both builds.

Contributions are accepted under the project’s GPL-3.0-only license.
