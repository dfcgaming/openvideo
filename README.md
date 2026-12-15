<p align="center"><img src="assets/logo.png" width="88" height="88" alt="OpenVideo logo"></p>

# OpenVideo — a native Windows video player in Rust

OpenVideo plays local video files in a native Win32 window. Drop in an MP4, MKV or WebM, choose an audio or subtitle track, and switch to an always-on-top mini player while you work. [libmpv](https://github.com/mpv-player/mpv) handles decoding and rendering, with hardware decoding enabled automatically when supported.

[Build on Windows](#build-on-windows) · [Keyboard shortcuts](#keyboard-shortcuts) · [Windows Media Player benchmark](benchmarks/README.md)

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
| Renderer | For the next launch, choose Automatic, Prefer Direct3D 11 or Prefer Vulkan. |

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

The build downloads a [pinned libmpv development archive](https://github.com/shinchiro/mpv-winbuild-cmake/releases/tag/20261210), verifies its SHA-256 on download and packages the program in the OpenVideo folder. Keep openvideo.exe and libmpv-2.dll together. The repository contains source and build scripts. Review the [mpv licensing terms](https://github.com/mpv-player/mpv/blob/master/Copyright) and bundled dependency licenses before redistributing binaries.

To open multiple files from PowerShell, pass their paths in playback order.

```powershell
./OpenVideo/openvideo.exe "D:\Videos\Part 1.mkv" "D:\Videos\Part 2.mp4"
```

To use OpenVideo by default, put the folder in a permanent location. In File Explorer, right-click a video and choose **Open with → Choose another app**. Select openvideo.exe and choose **Always**. Repeat for each video extension you want to associate.

## Keyboard shortcuts

| Key | Action |
| --- | --- |
| Ctrl+O | Open files |
| Space | Play or pause |
| ← / → | Back 10 seconds / forward 30 seconds |
| ↑ / ↓ or mouse wheel | Adjust volume |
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

**Startup time** · In six warm launches per app with the same local MP4, Windows reported the main window after a median **56.5 ms for OpenVideo** and **452.5 ms for Windows Media Player**. The first video frame can appear later. [Startup benchmark and raw timings](benchmarks/README.md#startup-time)

OpenVideo requests playback position asynchronously. It redraws the timeline only when the displayed second or slider pixel changes during steady playback. Pausing stops regular updates. The player reuses fonts and skips position requests while minimized or when fullscreen controls are hidden.

In three local 1080p playback runs, OpenVideo used a smaller median working set and more main-process CPU time than Windows Media Player.

| Median across three runs | OpenVideo | Windows Media Player |
| --- | ---: | ---: |
| Mean working set | 155.7 MiB | 246.1 MiB |
| Process CPU time per second | 81.70 ms | 15.43 ms |

The playback measurements cover each main process only. GPU work, helper processes and playback quality are outside this comparison.

See [benchmark methodology and raw measurements](benchmarks/README.md) to reproduce the comparison. If you report a playback problem, include the Windows build, container, codecs and hardware decoding mode from **Media information**. Omit private paths and filenames.
