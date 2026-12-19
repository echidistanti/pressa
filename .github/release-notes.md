Torchio 0.2.1 adds a right-click menu to the suffix field. Settings are kept.

**Fixed**

- **Right-click menu.** The suffix field now has a right-click menu with Cut, Copy and Paste, showing the keys that do the same (⌘ on macOS, Ctrl elsewhere). Before, a right click there did nothing on every system.

**Downloads**

- `torchio-0.2.1-windows-x64-setup.exe`: per-user installer, no administrator rights.
- `torchio-0.2.1-windows-x64.7z`: portable.
- `torchio-0.2.1-linux-x86_64.AppImage`: Linux x86-64, with update information for Gear Lever and AppImageUpdate (the `.zsync` file goes with it).
- `torchio-0.2.1-macos-arm64.zip`: macOS on Apple Silicon. The app has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security* and press *Open Anyway*, once, or download it with `curl` as the README shows. GitHub's Mac machines are often busy, so it can appear a while after the others.

Torchio is a fork of [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools; see the README for why.
