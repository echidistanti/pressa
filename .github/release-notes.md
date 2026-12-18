Torchio 0.2.0 is the first build for macOS. Settings are kept.

**New**

- **macOS.** Torchio runs on Macs with Apple Silicon (M1 and later), as `Torchio.app` with the system's own window frame and buttons. Shortcuts use ⌘, and comics can be dropped on the window. The app has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security* and press *Open Anyway*, once. Downloading it with `curl` in Terminal, as the README shows, skips that step.

**Downloads**

- `torchio-0.2.0-windows-x64-setup.exe`: per-user installer, no administrator rights.
- `torchio-0.2.0-windows-x64.7z`: portable.
- `torchio-0.2.0-linux-x86_64.AppImage`: Linux x86-64, with update information for Gear Lever and AppImageUpdate (the `.zsync` file goes with it).
- `torchio-0.2.0-macos-arm64.zip`: macOS on Apple Silicon. GitHub's Mac machines are often busy, so it can appear a while after the others.

**Status.** Linux: tried on a real desktop, works. Windows: built and packaged by GitHub Actions, not yet tried on a real machine, so it stays *testing*. macOS: built, tested and started by GitHub Actions on Apple Silicon, not yet tried on a real Mac, so it is *testing* too.

Torchio is a fork of [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools; see the README for why.
