Files can now be dragged onto Pressa on Linux under Wayland too. The window was rebuilt for it and looks and works as before.

**Changed**

- **Drag and drop on Wayland.** Drop comics or whole folders anywhere on the window. `PRESSA_X11` is no longer needed and is gone.
- **A new window, in the same place.** It is drawn with GPUI instead of egui: same layout, same settings, same shortcuts. The engine and the settings file did not change.
- **Paste copied files.** Files copied in the file manager go into the list with Ctrl+V (Cmd+V on macOS), besides their paths as text.

**Good to know**

- The downloads are larger than those of 0.4.0.
- macOS 12 or newer is needed now; it was 11.
- On Linux the window needs Vulkan or OpenGL. If it stays black on a computer without a graphics card, the README says what to do.

**Downloads**

- `pressa-0.5.0-windows-x64-setup.exe`: per-user installer, no administrator rights.
- `pressa-0.5.0-windows-x64.7z`: portable.
- `pressa-0.5.0-linux-x86_64.AppImage`: Linux x86-64, with update information for Gear Lever and AppImageUpdate (the `.zsync` file goes with it; the `torchio-*.zsync` copy is for AppImages from before the rename and can be ignored).
- `pressa-0.5.0-macos-arm64.zip`: macOS on Apple Silicon. The app has no Apple developer signature, so the first start is refused: open *System Settings → Privacy & Security* and press *Open Anyway*, once, or download it with `curl` as the README shows. GitHub's Mac machines are often busy, so it can appear a while after the others.

Pressa is a fork of [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools; see the README for why.
