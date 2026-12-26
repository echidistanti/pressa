# Third-Party Licenses

This file documents third-party native components and selected Rust dependency notices.
It is not an exhaustive notice for Rust crate dependencies; those are recorded in `Cargo.lock`
and, where needed, in a generated dependency-license report.

## GPUI

- Purpose: the window: drawing, text, input, drag and drop
- Packages: `gpui 0.3.0` and the `gpui_*` crates that go with it, pinned in `Cargo.lock`
- License: Apache-2.0
- Runtime: draws with Direct3D 11 on Windows, Metal on macOS, Vulkan or OpenGL on Linux, all part of the system
- Release archives include the license text at `third_party/gpui/LICENSE`

## GPUI Kit

- Purpose: the controls of the window that Pressa does not draw itself (menus, text fields, tooltips, scroll bars)
- Packages: `gpui-kit 1.1.0`, `gpui-component 1.1.0`, `gpui-base 1.1.0`, `gpui-kit-assets 1.1.0`
- License: Apache-2.0
- Release archives include the license text at `third_party/gpui-kit/LICENSE`

## Lucide

- Purpose: the icons in `gpui-kit-assets`, embedded in the program
- License: ISC, with parts from Feather under MIT
- Release archives include the license text at `third_party/lucide/LICENSE`

## rars

- Purpose: RAR/CBR archive metadata and sequential entry reads
- Package: `rars 0.13.2`, pinned in `Cargo.toml` and `Cargo.lock`
- License: Apache-2.0, as declared by the crate
- Build/runtime: pure Rust; no bundled UnRAR source, native UnRAR build, or UnRAR DLL

## dav1d

- Purpose: AVIF decoding through `image/avif-native`
- License: BSD-2-Clause
- Build: statically linked into Pressa (built from source by `dav1d-sys` on Linux, from vcpkg on Windows)
- Runtime DLL: Not required
- Release archives include the license text at `third_party/dav1d/LICENSE`

## SVT-AV1

- Purpose: AVIF still-image encoding backend
- Version: v4.1.0
- License: BSD 3-Clause Clear
- Build: The native library obtained by `shiguredo_svt_av1` is statically linked
- Runtime DLL: Not required
- Release archives include the license text at `third_party/svt-av1/LICENSE`

## shiguredo_svt_av1

- Purpose: Rust bindings for SVT-AV1
- License: Apache-2.0
- Source: The `shiguredo_svt_av1` crate on crates.io
- Release archives include the license text at `third_party/shiguredo_svt_av1/LICENSE`

## Static image acceleration crates

- `fast_image_resize` — MIT OR Apache-2.0; Rust SIMD resize implementation
- `turbojpeg` / `turbojpeg-sys` — Unlicense OR MIT Rust bindings; libjpeg-turbo is statically built with CMake
- `libwebp-sys` — MIT Rust bindings and BSD 3-Clause libwebp native library, statically linked
- These components do not require additional runtime DLLs in the release package. Their exact versions and transitive notices are recorded in `Cargo.lock` and the generated dependency-license report.
