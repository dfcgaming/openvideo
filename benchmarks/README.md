# OpenVideo vs Windows Media Player

## Experimental Windows playback

The Windows mode in the development build averaged **50% less process CPU time** than the default libmpv mode on this clip. Media Player still had the lowest mean. The short trials varied substantially, so individual wins are inconclusive.

| Player | Round 1 | Round 2 | Round 3 | Mean CPU ms/s | Mean working set MiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| OpenVideo (libmpv) | 80.77 | 80.92 | 69.24 | 76.98 | 154.4 |
| OpenVideo (Windows) | 44.23 | 50.09 | 21.20 | 38.51 | 178.6 |
| Windows Media Player | 55.94 | 3.85 | 25.06 | 28.28 | 243.7 |

Run `./benchmarks/playback.ps1 -CompareNative -Rounds 3 -Seconds 8` after building. The script rotates the order, warms each player for five seconds and samples its process for eight seconds. The 45-second 1080p30 H.264 test pattern has silent AAC audio. CPU time excludes shared processes such as the desktop compositor and audio service. The harness checks the native window title but does not measure rendered frame counts, power or visual quality. Separate smoke tests confirmed an advancing Windows playback clock and a switch to libmpv near the same position.

Media Player 11.2610.5.0 referenced MediaPlayerElement and loaded Media Foundation, Direct3D 11 and Microsoft's video decoder during playback. These observations informed an independent implementation using Windows.Media.Playback.MediaPlayer and a Windows composition surface. They do not establish which decoder ran on every frame or precisely how Microsoft configured it. OpenVideo keeps libmpv available for fallback, which adds memory overhead. Set `OPENVIDEO_ENGINE=windows` or `OPENVIDEO_ENGINE=mpv` to override the saved preference for a run.

## OpenVideo 0.2.0 vs Media Player

The following measurements cover the 0.2.0 release on the same laptop as the original comparison below. The playback test used the release executable with the pinned libmpv build. The startup test used the extracted public ZIP with the runtime already cached. Both measurements exclude the download and first-run question.

| Median | OpenVideo Auto | OpenVideo Classic | Windows Media Player |
| --- | ---: | ---: | ---: |
| Main process CPU time per second | 82.18 ms | 74.27 ms | 12.80 ms |
| Mean working set | 151.5 MiB | 152.8 MiB | 243.5 MiB |

Classic GPU used about 10% less median CPU time than Auto in these runs. The difference is small relative to the spread of the results. Media Player used less main-process CPU time in every round. OpenVideo Auto used about 38% less working-set memory at the median. GPU work, external services and driver processes are excluded.

[Raw playback measurements](playback-v0.2.0.csv) · [Raw startup measurements](startup-v0.2.0.csv)

The playback test rotated the launch order of the three configurations across three rounds. Each run used the same generated 1080p H.264 MP4, a five-second warm-up and a six-second sample with memory readings every second. Classic prefers the original mpv GPU renderer with Direct3D 11. Auto prefers gpu-next. To reproduce, use the commands below from the project root after building and completing the first-run download.

```powershell
./benchmarks/playback.ps1 -CompareClassic -Seconds 6 -Rounds 3
./benchmarks/startup.ps1 -Rounds 6
```

**Warm window startup** · OpenVideo 0.2.0 took a median 63 ms (55–70 ms), compared with 418 ms (376–537 ms) for Media Player. This used one discarded warm-up and six measured launches per player, alternating order. Timing ends at a nonzero main window handle. Neither the first visible frame nor a cold launch after reboot was measured. For a ZIP build, pass -Executable with the path to the extracted openvideo.exe to startup.ps1.

## Earlier comparisons · 0.1.0


These recorded comparisons use OpenVideo 0.1.0. Before repeating the tests on 0.2.0, complete the one-time playback engine download and close the app. The benchmark scripts suppress the default-app question.

## Startup time

How long does it take Windows to report a main window after opening a local MP4? In six warm launches per app, OpenVideo reached this milestone a median **396 ms earlier** on the test laptop.

| Launch to main window | OpenVideo | Windows Media Player |
| --- | ---: | ---: |
| Median | 56.5 ms | 452.5 ms |
| Fastest | 54 ms | 437 ms |
| Slowest | 69 ms | 479 ms |

[All 12 timings](startup-results.csv) · [PowerShell script](startup.ps1)

The test uses the same machine and synthetic 1080p MP4 described below. Each app got one unmeasured warm-up. The script alternated which app went first, closed each process between trials and left the Windows file cache intact. These are fresh processes with warm caches. Cold launches after reboot may differ.

Timing begins just before the file launch request. OpenVideo uses Process.Start and packaged Media Player uses ActivateForFile. The clock stops at the first nonzero MainWindowHandle after the launch call returns. The script requests 10 ms between checks. Scheduler delays and time spent in the different launch APIs are included. A window can be detected before its contents are drawn. **This test does not measure first frame, audio onset or responsiveness.**

To reproduce, build the app and generate the clip using the [playback instructions](#reproduce). Close both players, then run the following in PowerShell 7 from the repository root.

```powershell
./benchmarks/startup.ps1 -Rounds 6
```

The script writes target/startup.csv. Round zero is the warm-up and is omitted from the CSV.

## Playback resource use

This test measures resource use during playback on one Windows machine. It cannot establish which player starts faster, delivers smoother frames or uses less battery.

| Round | OpenVideo CPU ms/s | Media Player CPU ms/s | OpenVideo MiB | Media Player MiB |
| --- | ---: | ---: | ---: | ---: |
| 1 | 118.80 | 3.08 | 155.7 | 245.7 |
| 2 | 81.70 | 15.43 | 153.8 | 246.4 |
| 3 | 66.38 | 24.65 | 159.2 | 246.1 |
| **Median** | **81.70** | **15.43** | **155.7** | **246.1** |

OpenVideo used 90.4 MiB less working-set memory at the median, about 37%. Media Player used less main-process CPU time in every round. CPU readings varied considerably. [Raw CSV](results.csv) uses decimal points.

## Test setup

- Windows build 26300, AMD Ryzen 7 8845HS, AMD Radeon graphics and NVIDIA GeForce RTX 4060 Laptop GPU. GPU selection was automatic.
- Microsoft Media Player 11.2610.5.0 and OpenVideo 0.1.0, x64 release build with libmpv from the 20261210 archive.
- FFmpeg N-92722-gf22fcd4483 generated 45 seconds of testsrc2 at 1920 × 1080, 30 fps, H.264, YUV 4:2:0 and silent stereo AAC at 48 kHz.
- The script launched one player at a time with the same local MP4, waited five seconds after launch and sampled for ten seconds. OpenVideo ran first in rounds 1 and 3. Media Player ran first in round 2.
- CPU ms/s is the change in process CPU time divided by measured wall time. A fully occupied logical processor corresponds to 1,000 ms/s. Working set is the arithmetic mean of ten once-per-second samples of WorkingSet64, including shared pages. Each column reports the median of three run values.

Each player used its normal window and playback defaults. The script checks window responsiveness. It does not verify each decoded frame, enforce identical window sizes or isolate background load. A separate spot check during the run showed Windows reporting Media Player as playing. Differences in where each player performs decoding, audio and presentation work can affect the comparison. System services, other processes, GPU utilization and graphics memory are excluded.

## Reproduce

Build from the [project root](../README.md#build-on-windows). Install FFmpeg with libx264 support and the modern Windows Media Player app. Close both players first. Leave the machine idle while the benchmark opens and closes six player windows. The generated clip may appear in recent files.

```powershell
. ./build.ps1
./benchmarks/playback.ps1 -Ffmpeg ffmpeg -Rounds 3 -Seconds 10
cargo test --release -- --include-ignored
```

The [script](playback.ps1) writes target/OpenVideo-Benchmark.mp4 and target/playback.csv. These files are local and regenerated on each run. The playback event test uses this clip with null audio and video outputs to verify that duration, position and pause reach the Rust event handler.

## GPU modes

Run the following from the repository root in PowerShell 7 after generating the clip with playback.ps1. The script runs only OpenVideo. It overrides renderer and decoder settings in each test process without changing your saved preferences.

```powershell
./benchmarks/gpu.ps1 -Rounds 3 -Seconds 4
```

This separate comparison uses the same 1080p H.264 file and machine as the Windows Media Player test. The script rotates the starting mode each round, waits four seconds after starting each process and measures four seconds of playback. The timed player exits about two seconds after sampling ends. Decoder, texture and drop counters come from libmpv at exit. The script also checks that playback advanced. The [raw results](gpu-results.csv) list all runs. CPU and memory figures are medians across the three runs for each mode.

| Renderer preference | Decoder | CPU ms/s | Working set MiB |
| --- | --- | ---: | ---: |
| Automatic | D3D11VA | 61.57 | 160.4 |
| Direct3D 11 | D3D11VA with zero-copy enabled | 57.57 | 164.8 |
| Vulkan | NVIDIA NVDEC | 100.39 | 514.3 |
| Direct3D 11 | Software | 188.49 | 235.7 |

All 12 runs reported zero decoder and renderer drops. Automatic GPU decoding used about 67% less median main-process CPU time than software decoding. Zero-copy had the lowest median CPU time, but the difference from automatic was small relative to run-to-run variation. Automatic remains the default.

The renderer column describes the requested preference. A separate diagnostic run confirmed that Vulkan initialized the winvk context on the RTX 4060 Laptop GPU and used NVDEC. Automatic decoding used D3D11VA on this machine. A zero-copy request enables the libmpv option and does not measure individual memory transfers. The CPU row still uses GPU presentation.

These short runs exclude GPU utilization, dedicated video memory and power draw. CPU time varied between runs. Compare modes within this table only. The Windows Media Player comparison above used a different build and sampling window.
