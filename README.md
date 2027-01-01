<p align="center"><img src="crates/pressa/assets/icon-128.png" width="104" alt="Pressa logo"></p>

<h1 align="center">Pressa</h1>

<p align="center"><b>Shrink your comic archives for e-readers and tablets.</b><br>
For Windows, Linux and macOS. Written in Rust, a fork of <a href="https://github.com/cbz-tools/cbz-tools-optimizer">cbz-tools-optimizer</a> by cbz-tools.</p>

<p align="center">
  <a href="https://github.com/echidistanti/pressa/releases/latest"><img src="https://img.shields.io/github/v/release/echidistanti/pressa?label=version&color=3d5fbf" alt="Latest release"></a>
  <a href="https://github.com/echidistanti/pressa/releases"><img src="https://img.shields.io/github/downloads/echidistanti/pressa/total?label=downloads&color=3d5fbf" alt="Total downloads"></a>
  <a href="https://github.com/echidistanti/pressa/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/echidistanti/pressa/ci.yml?branch=master&label=CI&color=3d5fbf" alt="CI status"></a>
  <img src="https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-3d5fbf" alt="Windows, Linux and macOS">
  <img src="https://img.shields.io/badge/Rust-GPUI-3d5fbf" alt="Built with Rust and GPUI">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3d5fbf" alt="MIT license"></a>
</p>

<p align="center">
  <img src="docs/window.png" alt="Pressa optimizing four comics to WebP: two done at 94% smaller, two in progress">
</p>

<div align="center">

### Download

| | Pressa 0.5.1 |
| --- | --- |
| **Windows, installer (recommended)** | [pressa-0.5.1-windows-x64-setup.exe](https://github.com/echidistanti/pressa/releases/download/v0.5.1/pressa-0.5.1-windows-x64-setup.exe) |
| **Windows, portable** | [pressa-0.5.1-windows-x64.7z](https://github.com/echidistanti/pressa/releases/download/v0.5.1/pressa-0.5.1-windows-x64.7z) |
| **Linux, AppImage** | [pressa-0.5.1-linux-x86_64.AppImage](https://github.com/echidistanti/pressa/releases/download/v0.5.1/pressa-0.5.1-linux-x86_64.AppImage) |
| **macOS, Apple Silicon** | [pressa-0.5.1-macos-arm64.zip](https://github.com/echidistanti/pressa/releases/download/v0.5.1/pressa-0.5.1-macos-arm64.zip) |

[All releases](https://github.com/echidistanti/pressa/releases) · [What each file does](#install) · [Requirements](#requirements) · [Which format](#which-format)

</div>

> [!IMPORTANT]
> Pressa is not code signed, so the first start asks for a confirmation. On Windows press *More info → Run anyway*; on macOS [install it with three lines](#macos-from-the-terminal) and nothing is asked. It is published only here, on [GitHub Releases](https://github.com/echidistanti/pressa/releases).

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>5</h3>kinds of archive<br><sub>CBZ, ZIP, CBR, RAR, EPUB</sub></td>
    <td align="center" width="25%"><h3>4</h3>picture formats<br><sub>JPEG, WebP, AVIF, PNG</sub></td>
    <td align="center" width="25%"><h3>7</h3>ready-made page sizes<br><sub>iPad, Air, Pro, Kindle, HD, Full HD, 4K</sub></td>
    <td align="center" width="25%"><h3>0</h3>network connections<br><sub>it never goes online</sub></td>
  </tr>
</table>

## Squeeze a whole shelf

A pressa is a press, the machine that squeezes. Add a pile of CBZ, CBR or EPUB files, pick the device you read on and a format, press **Optimize**. Every page is scaled to fit that screen and re-encoded, and a new, smaller archive is written next to the original, which is never touched. Up to version 0.2.1 it was called Torchio; the settings saved under that name are picked up.

<p align="center">
  <img src="docs/done.png" width="80%" alt="Four comics optimized to WebP: 448.1 MB down to 30.3 MB">
</p>

How much smaller depends on the scans. The original project reports a whole library going from 9.0 GB to 588 MB; on my 30-page test comic, lossy WebP at quality 85 takes 33.8 MB down to 3.2 MB.

<sub>Screenshots rendered on Linux with made-up comics: their plain grey test pages shrink more than real scans do.</sub>

## Why Pressa

- **Opens** ZIP, CBZ, RAR, CBR and image EPUB. RAR, CBR and EPUB come out as CBZ.
- **Fits pages** to iPad, iPad Air, iPad Pro, Kindle, HD, Full HD, 4K or a custom size, or leaves the size alone. Pages are only ever scaled down.
- **Writes** JPEG or WebP at the quality you choose, WebP lossless, AVIF, PNG, or keeps each page's own format. Animated GIF and WebP pages become animated WebP, timing kept.
- **Works on a list.** Add files, whole folders with their subfolders (files an earlier run wrote there are left out), files dropped on the window, or paths pasted from a file manager. Each row shows its pages as they are done, then the size before and after. Stop at any moment, or close the window (Pressa asks first): finished files stay, unfinished ones are cleaned up and stay in the list for the next run.
- **Leaves the originals alone.** The new file gets an ending (`_new` by default) or goes to a folder you choose. If a file with that name exists, Pressa skips it, replaces it or keeps both, as you prefer, and it refuses any setting that would write over an original.
- **Light or dark**, as the system or as you choose, with seven accent colors, at the end of *Customize*.
- **Remembers** your settings. The rest (resize filter, processor cores, animated pages) waits under *Customize*.

## Why a fork

[cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by cbz-tools is an excellent engine: fast, parallel, careful with archives, animations and odd formats. Pressa exists for two things it did not do.

1. **A desktop app on Linux too.** The original ships its graphical app for Windows only; on Linux and macOS there is the command line. I wanted the same tool as a window on my Linux machine, written in Rust like the engine, and in the same family as my other apps, [Camallo](https://github.com/echidistanti/camallo) and [Stiva](https://github.com/echidistanti/stiva). Pressa is that window, and the same program runs on Windows and on Macs with Apple Silicon.
2. **Lossy WebP.** The original writes WebP only lossless. That is right for pages that must stay exact, but for scanned comics it makes files larger than JPEG: on the test comic above, 11.7 MB lossless against 5.7 MB for JPEG. Lossy WebP at a quality setting is what makes WebP worth choosing: 3.2 MB for the same comic, in about the time JPEG takes. Pressa adds it to the engine, and the command-line tool gets it too (`--output-format webp-lossy`).

### What comes from where

| Part | Status |
| --- | --- |
| Engine, `crates/core` | From cbz-tools-optimizer 0.3.2, with two changes: lossy WebP output, and *Keep* re-encodes lossy WebP pages as lossy WebP (the original made them lossless, and larger). |
| Command-line tool, `crates/cli` | From the original, plus the `webp-lossy` format. |
| Windows GUI and its launcher | Removed. Pressa's window uses the same library but shares no code with it. The launcher existed to unpack `dav1d.dll` at run time; dav1d is now linked into the program. |
| `crates/pressa` | New: the desktop app, in [GPUI](https://gpui.rs) with [GPUI Kit](https://gpui-kit.com). |
| Packaging | New: Windows installer and portable 7z, Linux AppImage with update information. |

Changes to the engine are kept small on purpose, so that new versions of the original can be merged in. All the credit for resizing and encoding speed goes to cbz-tools.

## Install

| File | What it is |
| --- | --- |
| `pressa-<version>-windows-x64-setup.exe` | Installer for your user only, no administrator rights. On uninstall it asks whether to remove the settings too; it never touches your comics. |
| `pressa-<version>-windows-x64.7z` | Portable: `pressa.exe` and the license texts. |
| `pressa-<version>-macos-arm64.zip` | `Pressa.app` for Macs with Apple Silicon (M1 and later). Unzip it and move the app to *Applications*. No update notice on macOS: download the next release by hand. |
| `pressa-<version>-linux-x86_64.AppImage` | One file for Linux x86-64. `chmod +x` it and run it. It carries its update information, so Gear Lever, AppImageUpdate and similar tools see new releases and download only what changed (the `.zsync` file beside it is what they read). A Torchio AppImage finds Pressa as its update. |

On macOS the first start is refused: open *System Settings → Privacy & Security*, scroll to the line about Pressa and press *Open Anyway*. That is needed once for each version.

### macOS, from the Terminal

A file downloaded with `curl` is not marked as coming from the internet, so macOS opens the app without the *Open Anyway* step. Paste this in the Terminal:

```sh
v=0.5.1
curl -fLO "https://github.com/echidistanti/pressa/releases/download/v$v/pressa-$v-macos-arm64.zip"
ditto -x -k "pressa-$v-macos-arm64.zip" /Applications
```

The same three lines with a newer version update it.

### Requirements

Windows 11, 64-bit, with a Direct3D 11 graphics driver (Windows 10 may work; not checked).

Linux x86-64 with glibc 2.35 or newer (Ubuntu 22.04, Debian 12, Fedora 36 or later), X11 or Wayland, a graphics driver with Vulkan or, failing that, OpenGL (Mesa has both), and `xdg-desktop-portal` for the file dialogs, which every mainstream desktop has. AppImages need FUSE 2 (`libfuse2`), or start it with `--appimage-extract-and-run`.

macOS 12 or newer on Apple Silicon, drawn with Metal; Intel Macs are not supported.

## Using it

1. **Add comics:** *Add Files…*, *Add Folder…*, paste paths you copied in your file manager, drop files or folders anywhere on the window (on Linux both under X11 and under Wayland), or pass them on the command line.
2. **Choose a page size and a format.** Unsure? JPEG at 85 is the original project's default and opens everywhere; WebP at 85 makes smaller files if your reader opens WebP.
3. **Optimize.** Each file shows its progress and then what it saved.

| Keys | Does |
| --- | --- |
| `Ctrl+O` | Add files |
| `Ctrl+Shift+O` | Add a folder |
| `Ctrl+V` | Add the paths on the clipboard |
| `Ctrl+Enter` | Optimize |
| `Esc` | Stop, after asking (a second `Esc` keeps going) |
| `Ctrl +` / `Ctrl −` | Make the whole window larger or smaller (remembered) |

`Ctrl 0` goes back to the normal size. On macOS every `Ctrl` is `⌘`.

### Which format

| Format | When |
| --- | --- |
| **JPEG** | The safe choice: small files that every reader opens. |
| **WebP** | Smaller than JPEG for the same look. Some older readers and devices can't open WebP. |
| **WebP, Lossless** | Exact pages; larger files, slow to write. For pages that must not change. |
| **AVIF** | Often the smallest; slower to write, and fewer readers open it. Uses a fixed quality. |
| **PNG** | Lossless and the largest. |
| **Keep** | Each page keeps its own format and is only resized. |

### About the page sizes

The sizes are boxes a page must fit inside, width × height, as in the original project. iPad, iPad Air, iPad Pro, HD, Full HD and 4K are landscape boxes, so a portrait page is limited by the height: the iPad box makes a tall page 1536 pixels high. Kindle is a portrait box. For your own screen, use *Custom*.

## Design

The window follows Apple's Human Interface Guidelines on usability, adapted to a cross-platform app: text no smaller than 12 points, controls at least 28 points tall, readable text at a contrast of 4.5:1 or more, a visible focus ring and a shortcut for every main action, every custom control named for screen readers, errors shown next to the file they concern, and no animation when Windows, macOS or GNOME is set to reduce motion. The two themes and the title bar are those of Stiva and RenameBot; on macOS the system's own window buttons sit on that bar.

## Workspace layout

| Path | Contents |
| --- | --- |
| `crates/pressa` | The app: window, list, settings, worker thread |
| `crates/core` | The engine from cbz-tools-optimizer (archives, resizing, encoders) |
| `crates/cli` | The original command-line tool |
| `installer/pressa.iss` | Windows installer |
| `packaging/linux` | AppImage script and desktop entry |
| `packaging/macos` | Mac app script and `Info.plist` |
| `.github/workflows` | CI and releases |

## Building from source

You need Rust (stable), CMake and NASM for libjpeg-turbo; SVT-AV1 is fetched prebuilt by its crate. dav1d comes either from the system (`libdav1d-dev` or `dav1d-devel`) or from its own sources, which needs Meson and Ninja. On Linux the window needs the headers of Wayland, X11 and fontconfig, as in the first line; on macOS the Xcode command line tools are enough:

```sh
sudo apt install libwayland-dev libxkbcommon-x11-dev libx11-xcb-dev libfontconfig-dev   # Ubuntu, Debian
cargo run -p pressa                                   # debug build, with the system's dav1d
cargo test -p pressa -p cbz-tools-optimizer-core
SYSTEM_DEPS_DAV1D_BUILD_INTERNAL=always SYSTEM_DEPS_DAV1D_LINK=static \
  cargo build --release -p pressa                     # as the releases are built
packaging/linux/build-appimage.sh 0.6.0                # → dist/pressa-0.6.0-linux-x86_64.AppImage
packaging/macos/build-app.sh 0.6.0                     # on macOS → dist/pressa-0.6.0-macos-arm64.zip
cargo run -p cbz-tools-optimizer-cli -- --help         # the command-line tool
```

On Windows use the MSVC toolchain; `scripts/windows-dav1d.ps1` sets up dav1d with vcpkg, as the release workflow does. On macOS, `brew install meson ninja` and build dav1d from its sources as above, so the app does not depend on Homebrew's library.

**Releases are built by GitHub.** `ci.yml` builds `pressa.exe`, the AppImage and the Mac app, runs the tests and starts the three of them on every push. `release.yml`, started by hand with a tag name, builds the 7z, the [Inno Setup](https://jrsoftware.org/isinfo.php) installer, the AppImage with its `.zsync` and the zipped Mac app, and leaves them in a draft release that is published by hand.

## Privacy

No accounts, no telemetry, no network: Pressa never goes online.

The settings are one file: `%APPDATA%\pressa\settings.json` on Windows, `~/.config/pressa/settings.json` on Linux, `~/Library/Application Support/pressa/settings.json` on macOS.

## Acknowledgements

The engine is [cbz-tools-optimizer](https://github.com/cbz-tools/cbz-tools-optimizer) by [cbz-tools](https://github.com/cbz-tools): all the credit for resizing and encoding speed goes there. The window is drawn by [GPUI](https://gpui.rs) with [GPUI Kit](https://gpui-kit.com), both Apache-2.0, and a few icons of [Lucide](https://lucide.dev) (ISC). These, the codecs linked into the program (libjpeg-turbo, libwebp, SVT-AV1, dav1d) and their licenses are listed in [THIRDPARTY_LICENSES.md](THIRDPARTY_LICENSES.md).

## Author & License

- **Author:** [echidistanti](https://github.com/echidistanti)
- **License:** [MIT](LICENSE), © 2026 [cbz-tools](https://github.com/cbz-tools) for cbz-tools-optimizer, © 2026 echidistanti for Pressa
