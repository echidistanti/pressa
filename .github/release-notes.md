Every button that does something now has an icon beside its words.

**Changed**

- **Icons in the buttons.** Add Files, Add Folder, Optimize, Stop, Clear Finished and the others are easier to find at a glance. Answers that change nothing stay words only, and screen readers still hear just the words.
- **Narrow windows.** In a window made as narrow as it goes, the buttons above the list that do not fit move to a second line.

**Downloads**

- `pressa-0.5.1-windows-x64-setup.exe`: per-user installer, no administrator rights.
- `pressa-0.5.1-windows-x64.7z`: portable.
- `pressa-0.5.1-linux-x86_64.AppImage`: Linux x86-64, with update information for Gear Lever and AppImageUpdate (the `.zsync` file goes with it; the `torchio-*.zsync` copy is for AppImages from before the rename and can be ignored).
- `pressa-0.5.1-macos-arm64.zip`: macOS on Apple Silicon. The app has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security* and press *Open Anyway*, once, or download it with `curl` as the README shows. GitHub's Mac machines are often busy, so it can appear a while after the others.

Pressa is a fork of [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools; see the README for why.
