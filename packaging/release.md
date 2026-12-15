# OpenVideo v0.2.0 for Windows x64

Choose **OpenVideo-0.2.0-x64-Setup.exe** for a per-user installation with a Start menu shortcut, or **OpenVideo-0.2.0-x64.zip** to run from an extracted folder. The source archives are for developers.

Both packages are unsigned. On first launch OpenVideo downloads the pinned libmpv runtime archive (31 MB) from GitHub and verifies its SHA-256. Windows 11 x64 with curl and 7z-capable Windows tar is recommended. Both editions use a per-user cache, which remains after uninstall.

- A one-time default-player prompt and a Settings button for changing your mind. Windows confirms your choices.
- Smoother scrubbing and smaller progress-bar repaints.
- Automatic GPU decoding, Direct3D 11 zero-copy and Vulkan rendering preferences.
- Queue, repeat, mini player, subtitle synchronization and frame stepping.

[Keyboard shortcuts](https://github.com/dfcgaming/openvideo#keyboard-shortcuts) · [Benchmarks](https://github.com/dfcgaming/openvideo/tree/main/benchmarks) · [Report a problem](https://github.com/dfcgaming/openvideo/issues)

Verify downloads with Get-FileHash in PowerShell and compare with SHA256SUMS.txt below.
