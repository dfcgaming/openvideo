# OpenVideo v0.3.0 for Windows x64

Choose **OpenVideo-0.3.0-x64-Setup.exe** for a per-user installation with a Start menu shortcut, or **OpenVideo-0.3.0-x64.zip** to run from an extracted folder. The source archives are for developers.

Both packages are unsigned. On first launch OpenVideo downloads the pinned libmpv runtime archive (31 MB) from GitHub and verifies its SHA-256. Windows 11 x64 with curl and 7z-capable Windows tar is recommended. Both editions use a per-user cache, which remains after uninstall.

- Enable **Settings → Windows playback (MP4)** and reopen a local MP4 or M4V to try the new engine. The title ends in “OpenVideo · Windows” while active.
- On one 1080p H.264 test clip, this mode used about half the process CPU time of the default libmpv mode and about 24 MiB more memory. Windows Media Player still averaged lower CPU time. Results vary by hardware and media.
- libmpv remains the default. Queues and advanced controls use libmpv. Switching engines during playback resumes near the same position.
- Shared preference handling and benchmark measurements, with expanded test coverage.

[Keyboard shortcuts](https://github.com/dfcgaming/openvideo#keyboard-shortcuts) · [Benchmarks](https://github.com/dfcgaming/openvideo/tree/main/benchmarks) · [Report a problem](https://github.com/dfcgaming/openvideo/issues)

Verify downloads with Get-FileHash in PowerShell and compare with SHA256SUMS.txt below.
