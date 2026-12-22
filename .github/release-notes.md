Pressa now asks before a run is stopped by mistake, and the keyboard goes through the window in the order it is read.

**Changed**

- **A question before stopping.** Pressing Esc or closing the window during a run asks first. *Keep Optimizing* comes first and the stop is in red; a second Esc keeps going. Files already done stay either way.
- **The keyboard follows the window.** Tab goes through the files, then the settings, then *Optimize*, and along each row from left to right. A control reached with Tab scrolls into view.
- **A plainer bottom bar.** The run on the left, *Stop* on the right: the greyed *Optimizing…* button is gone. During a run the settings say why they cannot be changed.
- **New screenshots** in the README, with the Pressa name and colour.

**Downloads**

- `pressa-0.4.0-windows-x64-setup.exe`: per-user installer, no administrator rights.
- `pressa-0.4.0-windows-x64.7z`: portable.
- `pressa-0.4.0-linux-x86_64.AppImage`: Linux x86-64, with update information for Gear Lever and AppImageUpdate (the `.zsync` file goes with it; the `torchio-*.zsync` copy is for AppImages from before the rename and can be ignored).
- `pressa-0.4.0-macos-arm64.zip`: macOS on Apple Silicon. The app has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security* and press *Open Anyway*, once, or download it with `curl` as the README shows. GitHub's Mac machines are often busy, so it can appear a while after the others.

Pressa is a fork of [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools; see the README for why.
