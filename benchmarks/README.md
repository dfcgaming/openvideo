# OpenVideo vs Windows Media Player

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
