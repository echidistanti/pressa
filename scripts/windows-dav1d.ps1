# Installs dav1d as a static library with the dynamic C runtime (vcpkg triplet x64-windows-static-md), and points
# pkg-config at it, so dav1d-sys links it into pressa.exe and no dav1d.dll has to travel with the program.
# Adapted from the original project's release workflow, which used the DLL build. It also makes sure of NASM, which
# libaom (the AVIF encoder) is assembled with.
$ErrorActionPreference = "Stop"
$triplet = "x64-windows-static-md"
C:\vcpkg\vcpkg.exe install "dav1d:$triplet"
if ($LASTEXITCODE -ne 0) { throw "vcpkg failed" }

$prefix = "C:/vcpkg/installed/$triplet"
$src = "$prefix/lib/pkgconfig/dav1d.pc"
$pkgConfig = Get-ChildItem "C:\vcpkg\downloads\tools\msys2" -Recurse -Filter pkg-config.exe |
  Where-Object { $_.FullName -match "\\mingw64\\bin\\pkg-config\.exe$" } |
  Sort-Object FullName -Descending | Select-Object -First 1 -ExpandProperty FullName
if (!(Test-Path $src) -or !$pkgConfig) { throw "dav1d or pkg-config was not installed by vcpkg" }

$dir = Join-Path $env:RUNNER_TEMP "dav1d-pkgconfig"
New-Item -ItemType Directory -Force -Path $dir | Out-Null
(Get-Content $src) `
  -replace '^prefix=.*', "prefix=$prefix" `
  -replace '^includedir=.*', 'includedir=${prefix}/include' `
  -replace '^libdir=.*', 'libdir=${prefix}/lib' `
  -replace '"-L\$\{libdir\}"', '-L${libdir}' `
  -replace '"-I\$\{includedir\}"', '-I${includedir}' |
  Set-Content (Join-Path $dir "dav1d.pc")

Add-Content $env:GITHUB_ENV "PKG_CONFIG_PATH=$($dir.Replace('\', '/'))"
Add-Content $env:GITHUB_ENV "PKG_CONFIG=$pkgConfig"
Add-Content $env:GITHUB_ENV "SYSTEM_DEPS_DAV1D_LINK=static"

if (!(Get-Command nasm -ErrorAction SilentlyContinue)) {
  if (!(Test-Path "C:\Program Files\NASM\nasm.exe")) { choco install nasm --no-progress -y }
  Add-Content $env:GITHUB_PATH "C:\Program Files\NASM"
}
