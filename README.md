![OpenVideo for Windows](docs/banner.svg)

# OpenVideo — a native Windows video player in Rust

[**Download the Windows x64 installer**](https://github.com/dfcgaming/openvideo/releases/download/v0.3.1/OpenVideo-0.3.1-x64-Setup.exe) · [Portable ZIP](https://github.com/dfcgaming/openvideo/releases/download/v0.3.1/OpenVideo-0.3.1-x64.zip) · [Website](https://dfcgaming.github.io/openvideo/) · [Release notes and checksums](https://github.com/dfcgaming/openvideo/releases/tag/v0.3.1)

Play MP4, MKV, WebM and other local videos in a native Win32 window. OpenVideo uses [libmpv](https://github.com/mpv-player/mpv) for GPU decoding and rendering. Choose Direct3D 11 or Vulkan, adjust subtitle timing and switch to an always-on-top mini player with one key.

[Controls](#keyboard-shortcuts) · [Build on Windows](#build-on-windows) · [Benchmarks](benchmarks/README.md) · [Roadmap](#roadmap)

**New in v0.3.1** · Click the speaker to open a compact vertical volume slider. Drag up or down to adjust the level while keeping the playback controls visible.

For lower CPU use on local MP4 and M4V files, enable **Settings → Windows playback (MP4)** and reopen the video. The title ends in “OpenVideo · Windows” when active. Queues, matching subtitle files and advanced controls use libmpv. See the [playback comparison](benchmarks/README.md#experimental-windows-playback).

## Install on Windows 11 x64

1. Run the per-user installer, or extract the portable ZIP and open **openvideo.exe**. Both builds are unsigned.
2. Connect to the internet on first launch. OpenVideo downloads a [pinned 31 MB libmpv archive](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210) from GitHub, checks its SHA-256 digest and caches the playback engine in `%LOCALAPPDATA%\OpenVideo`. Later launches work offline. The ZIP also uses this per-user cache.
3. Choose whether to use OpenVideo as your default video viewer. **Yes** opens Windows Default apps for confirmation. **No** dismisses the prompt permanently for that account. To reconsider, choose **Settings → Use as default video viewer**. Windows may require separate choices for each extension.

**WinGet** · The package ID is `dfcgaming.OpenVideo`. While [the WinGet submission](https://github.com/microsoft/winget-pkgs/pull/507668) is pending, use the direct downloads above. Once listed, install with `winget install --id dfcgaming.OpenVideo --exact`.

![OpenVideo home screen with Settings and quick access](docs/home.png)

## Playback controls

- **Queue** multiple files from Explorer, reorder playback with shuffle, or repeat one file or the entire queue.
- **Picture** adjustments include brightness, contrast, saturation, rotation, fit and fill.
- **Subtitles** support embedded tracks and external SRT, ASS, SSA and WebVTT files. Adjust size and timing independently of audio delay.
- **Navigation** includes frame stepping, 0.25× to 4× playback, fast keyframe previews while dragging and precise seeking on release.
- **Mini player** keeps video above other windows. Fullscreen hides the controls during playback.

Other supported containers include MOV, AVI, WMV, MPEG-TS and M4V. Codec, driver and subtitle format support varies. The queue and adjustments last for the current session. OpenVideo has no library index, casting or protected media playback.

## GPU acceleration and Vulkan

In a local 1080p H.264 test, automatic GPU decoding used 67% less median main-process CPU time than software decoding. All 12 runs reported zero dropped frames. [See the GPU benchmark](benchmarks/README.md#gpu-modes).

Press **H** or choose **Playback settings → GPU settings**. The first line shows the active decoder. The two groups control different stages of playback.

| Choice | What it does |
| --- | --- |
| Automatic GPU | Let libmpv select a supported hardware decoder, with software fallback. |
| D3D11 zero-copy | Request direct use of Direct3D 11 decoder textures. Best paired with Direct3D 11 rendering. Switch back to automatic if the picture breaks up. |
| CPU decoding | Decode in software while keeping GPU presentation. Useful for troubleshooting. |
| Renderer | For the next launch, choose Automatic, Prefer Direct3D 11, Prefer Vulkan or Classic GPU. |

Classic GPU uses the older mpv GPU renderer with Direct3D 11 preferred. It can reduce CPU work on some systems. Leave Automatic selected for the modern rendering path, especially for HDR. Both retain normal presentation synchronization.

Decoder selection applies to this session. Renderer preference is saved in %LOCALAPPDATA%\OpenVideo\renderer.txt. Reopen the app to apply it. Vulkan requires a compatible graphics driver. The renderer preference lists the alternate API second. A Vulkan renderer can use a separate hardware decoder such as NVIDIA NVDEC.

**Media information** shows the requested GPU API list, actual decoder (hwdec-current), interop path, pixel format and dropped frames. The API list is a preference, not proof of which driver initialized. [Compare the GPU modes](benchmarks/README.md#gpu-modes).

## Build on Windows

Use Windows x64, PowerShell 7, Git, [rustup](https://rustup.rs/) and Windows tar with 7z support. The build targets the Rust GNU toolchain. A separate MinGW installation may be needed on older toolchains.

```powershell
git clone https://github.com/dfcgaming/openvideo.git
cd openvideo
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup override set stable-x86_64-pc-windows-gnu
. ./build.ps1
cargo test --release
./OpenVideo/openvideo.exe
```

The build packages openvideo.exe in the OpenVideo folder. Building the installer also requires NSIS 3. Run **./packaging/release.ps1** with the path to makensis.exe. For offline use you can place the x64 libmpv-2.dll from the pinned build beside openvideo.exe before first launch.

To open multiple files from PowerShell, pass their paths in playback order.

```powershell
./OpenVideo/openvideo.exe "D:\Videos\Part 1.mkv" "D:\Videos\Part 2.mp4"
```

![Playback timeline and controls in motion](docs/timeline.gif)

## Keyboard shortcuts

Volume starts at 100%. For quiet recordings, drag past the 100% marker to boost up to 125% with libmpv. Boost may distort loud passages. Windows playback stops at 100%. Opening a file while boosted keeps libmpv active.

| Key | Action |
| --- | --- |
| Ctrl+O | Open files |
| Space | Play or pause |
| ← / → | Back 10 seconds / forward 30 seconds |
| Speaker button | Drag up or down in the compact popup. Click the speaker again to mute, or click outside or press Esc to close. |
| ↑ / ↓ or mouse wheel | Adjust volume by 5% |
| M | Mute |
| F or F11 / Esc | Toggle fullscreen / leave fullscreen |
| I | Toggle mini player |
| G | Open playback settings |
| H | GPU settings |
| Q | Show queue |
| P / N | Previous / next file |
| S / A | Cycle subtitles / audio tracks |
| Comma / period | Previous / next frame |

## Performance

![Comparison of warm startup, working set and CPU time](docs/benchmarks.svg)

These 0.2.0 results are from one machine. They exclude the first-run runtime download and default-app prompt.

**Startup time** · In six warm launches per app with the same local MP4, Windows reported the main window after a median **63 ms for OpenVideo** and **418 ms for Windows Media Player**. The first video frame can appear later. [Startup benchmark and raw timings](benchmarks/README.md)

OpenVideo requests playback position asynchronously. It redraws the timeline only when the displayed second or slider pixel changes during steady playback. Pausing stops regular updates. The player reuses fonts and skips position requests while minimized or when fullscreen controls are hidden.

In three local 1080p playback runs, OpenVideo used a smaller median working set and more main-process CPU time than Windows Media Player.

| Median across three runs | OpenVideo | Windows Media Player |
| --- | ---: | ---: |
| Mean working set | 151.5 MiB | 243.5 MiB |
| Process CPU time per second | 82.18 ms | 12.80 ms |

The table uses Automatic rendering. Classic GPU measured 74.27 ms of CPU time per second and 152.8 MiB. The playback measurements cover each main process only. GPU work, helper processes and playback quality are outside this comparison.

See [benchmark methodology and raw measurements](benchmarks/README.md) to reproduce the comparison. If you report a playback problem, include the Windows build, container, codecs and hardware decoding mode from **Media information**. Omit private paths and filenames.

## Roadmap

- Timeline previews and optional resume positions
- More keyboard customization and accessibility testing
- Broader HDR and AV1 hardware coverage
- Further CPU profiling across laptops and desktops

## Contributing

Run the release tests before submitting a patch. For changes to rendering or performance, include your Windows version, GPU, a reproducible test case and measurements. See [CONTRIBUTING.md](CONTRIBUTING.md).

## License

OpenVideo is licensed under [GPL-3.0-only](LICENSE). See [third-party notices](THIRD-PARTY.txt) for dependencies and the separately downloaded playback engine.
