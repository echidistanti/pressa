Torchio is now called Pressa. The name changes, the program does the same work, and your settings are kept.

**Changed**

- **New name.** "Torchio" read badly in English. Pressa is the same idea, a press that squeezes, and is said the same way in both languages. The repository moved to `echidistanti/pressa`; the old addresses lead here.
- **New look.** The accent is an ink blue instead of violet, and the icon is a flat tile with an open book. Each app of the family (Camallo, Stiva, RenameBot) now has its own colour.

**Moving from Torchio**

- **Settings** saved by Torchio are read on the first start.
- **Windows:** the installer updates Torchio in place and removes its old program file and shortcuts. On uninstall it offers to delete the settings of both names.
- **Linux:** a Torchio AppImage finds this release as its update in Gear Lever or AppImageUpdate (the `torchio-*.zsync` file is there for that and can be ignored).
- **macOS:** Pressa.app is a new app for macOS; delete Torchio.app from *Applications* by hand.

**Downloads**

- `pressa-0.3.0-windows-x64-setup.exe`: per-user installer, no administrator rights.
- `pressa-0.3.0-windows-x64.7z`: portable.
- `pressa-0.3.0-linux-x86_64.AppImage`: Linux x86-64, with update information for Gear Lever and AppImageUpdate (the `.zsync` file goes with it).
- `pressa-0.3.0-macos-arm64.zip`: macOS on Apple Silicon. The app has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security* and press *Open Anyway*, once, or download it with `curl` as the README shows. GitHub's Mac machines are often busy, so it can appear a while after the others.

Pressa is a fork of [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools; see the README for why.
