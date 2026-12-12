# Xtrude CAD — Windows build

Push/pull 3D modelling for precise 3D-printable parts: brackets, enclosures,
robot parts, PCB mounts, servo horns. Native Rust application (wgpu + egui).

<p align="right"><a href="https://www.buymeacoffee.com/mrcrafty"><img src="https://img.buymeacoffee.com/button-api/?text=Buy%20me%20a%20coffee&emoji=%F0%9F%8D%BA&slug=mrcrafty&button_colour=4fd64c&font_colour=000000&font_family=Lato&outline_colour=000000&coffee_colour=FFDD00" alt="Buy me a coffee" /></a></p>


This is a **personal fork of [xtrudecad/xtrude-cad](https://github.com/xtrudecad/xtrude-cad)**
that adds and documents a **Windows build**. Upstream is Linux-first; this fork
carries the small number of changes needed to build, run and install it on
Windows/MSVC, and a README covering that path.

## Status

Verified on Windows 11, Rust 1.98.0, MSVC 19.44 (VS 2022 BuildTools),
AMD Radeon 780M / Vulkan:

| Component | Status |
|---|---|
| `xtrude.exe` (app) | builds, runs, GPU adapter detected |
| `xtrude-step.exe` (STEP import, OpenCascade) | builds, tessellates real STEP files |
| Embedded application icon | in the PE; Explorer, taskbar, shortcuts pick it up |
| `cargo clippy -p xtrude-app -- -D warnings` | clean |
| `cargo test` | does **not** compile here — see *Known gaps* |

## Build

Prerequisites: a Rust toolchain (rustup), Visual Studio 2022 BuildTools with the
C++ workload, and CMake (see below).

`rust-toolchain.toml` pins **1.98.0** with rustfmt and clippy. rustup downloads
it on the first `cargo` command inside the repo — do not override it with stable.

```bash
git clone https://github.com/MrCraftyHNM/xtrude-cad.git
cd xtrude-cad
cargo build --release -p xtrude-app
```

Output: `target/release/xtrude.exe` (~27 MB). `target/` grows to ~1.3 GB.

### CMake on PATH (required, easy to miss)

`manifold-csg-sys` (a `xtrude-core` dependency) shells out to `cmake` from its
build script. VS 2022 BuildTools ships one but does not put it on PATH, so the
build dies with:

```
failed to run cmake configure: Error { kind: NotFound, message: "program not found" }
```

Add it for the session:

```bash
export PATH="/c/Program Files (x86)/Microsoft Visual Studio/2022/BuildTools/Common7/IDE/CommonExtensions/Microsoft/CMake/CMake/bin:$PATH"
```

Or permanently, at user scope (no admin), from PowerShell:

```powershell
$p = [Environment]::GetEnvironmentVariable("Path", "User")
$add = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin"
if ($p -notlike "*$add*") { [Environment]::SetEnvironmentVariable("Path", $p.TrimEnd(";") + ";" + $add, "User") }
```

Do not use `setx` for this — it truncates PATH at 1024 characters.

## Verify

```bash
./target/release/xtrude.exe --check     # GPU adapter, fonts, then OK
./target/release/xtrude.exe --version   # Xtrude CAD 0.1.0
```

STL, OBJ, glTF/GLB, COLLADA, DXF, 3MF and legacy IngeTrazo `.igz` import work
without any extra build.

## STEP import (OpenCascade, opt-in)

STEP is tessellated by a separate helper, `xtrude-step`. A plain build produces
a stub that reports STEP support as "not installed". Build the real one
(OpenCascade compiles from source; ~20–30 min cold):

```bash
CMAKE_POLICY_VERSION_MINIMUM=3.5 cargo build --release -p xtrude-step --features occt
```

`CMAKE_POLICY_VERSION_MINIMUM` exists because OCCT's bundled CMake files predate
CMake 4; CMake 3.x ignores it.

### Windows link fix (included in this fork)

OpenCascade's kernel calls Win32 registry, security-descriptor and message-box
APIs directly. `occt-sys` never emits `cargo:rustc-link-lib` for `advapi32` or
`user32`, and MSVC does not pull them in implicitly, so the link fails with 27
unresolved `__imp_*` symbols (`RegQueryValueExW`, `GetSecurityDescriptorDacl`,
`MessageBoxA`, `MessageBeep`, `AllocateAndInitializeSid`, …).

`crates/xtrude-step/build.rs` adds, target-gated so Linux is unaffected:

```rust
if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
    for lib in ["advapi32", "user32"] {
        println!("cargo:rustc-link-lib={lib}");
    }
}
```

Verify the helper against a real file. Pass a **native** path (`C:/...`), not an
MSYS `/c/...` path, or it reports "not a readable STEP file":

```bash
./target/release/xtrude-step.exe "C:/path/to/tests/data/step/cube.step" --chord-mm 0.01
# @progress 0.05 Reading the file…
# @progress 0.5  Tessellating…
# @progress 0.95 Sending the result…
# XTRUDESTEP… (binary payload)
```

## Windows-specific source changes

| File | Change |
|---|---|
| `crates/xtrude-step/build.rs` | link `advapi32` + `user32` for OpenCascade on Windows |
| `crates/xtrude-app/src/main.rs` | `windows_subsystem = "windows"` in release; `console::attach()` re-binds stdout so `--version`/`--check` still print from a terminal; `WAYLAND`/`XCB` imports cfg-gated to unix so `-D warnings` passes |
| `crates/xtrude-app/build.rs` | new: finds the newest Windows SDK `rc.exe` and compiles the icon resource |
| `crates/xtrude-app/icon.rc` | new: `1 ICON "../../resources/xtrude.ico"` |
| `resources/xtrude.ico` | new: 7 sizes (16/24/32/48/64/128/256) generated from `xtrude_256.png` |

The GUI-subsystem change is why the app opens without a black console window
behind it, and why double-clicking a shortcut behaves like a normal Windows app.
`console::attach()` opens the parent console only when stdout is actually
missing, so pipes and redirects keep working.

## Install

The app looks for the helper by name next to its own executable, so both files
must live in the same folder.

```
%LOCALAPPDATA%\Programs\Xtrude\
    xtrude.exe
    xtrude-step.exe
```

```powershell
$dest = "$env:LOCALAPPDATA\Programs\Xtrude"
New-Item -ItemType Directory -Force $dest | Out-Null
Copy-Item target\release\xtrude.exe, target\release\xtrude-step.exe $dest
```

Then make a shortcut to `xtrude.exe`. The icon is embedded in the binary, so the
shortcut needs no icon path. To run `xtrude` from any shell, add
`%LOCALAPPDATA%\Programs\Xtrude` to PATH (user scope, as above).

## Known gaps

- `cargo test` does not compile on Windows: `crates/xtrude-app/tests/it/test_packaging.rs`
  and `test_step_import.rs` use `std::os::unix::fs::PermissionsExt` without a
  `#[cfg(unix)]` guard. The tests are Linux-only (install script, executable
  bits); gating them would make the suite runnable here.
- No installer/uninstaller: a folder plus a shortcut, not an Add/Remove Programs
  entry.
- Only the paths above are exercised; individual modelling tools in the UI have
  not been systematically tested on Windows.
- Upstream CI runs exclusively on `ubuntu-24.04`, so none of this is covered by
  their pipeline, and the `occt` cache key hashes `crates/xtrude-step/build.rs`
  (a change there busts that cache once).

## Upstream relationship

```bash
git fetch upstream && git merge upstream/main   # keep in sync
```

`origin` = this fork, `upstream` = `xtrudecad/xtrude-cad`. No pull requests have
been opened against upstream from here.

## Licence and attribution

GPL-3.0-or-later. See `LICENSE`, `LICENSES/`, `AUTHORS`.

Xtrude CAD is itself derived from **IngeTrazo** by Marco Sumari Tellez and the
IngeTrazo contributors: it began as IngeTrazo's Python code, stripped of its
architecture/BIM/GIS/rendering features and rewritten in Rust. This fork adds
Windows build support and documentation only; the modelling application is
upstream's work. As a modified version, this notice is kept per GPL-3.0 §5a.


## Support

<a href="https://www.buymeacoffee.com/mrcrafty"><img src="https://img.buymeacoffee.com/button-api/?text=Buy%20me%20a%20coffee&emoji=%F0%9F%8D%BA&slug=mrcrafty&button_colour=4fd64c&font_colour=000000&font_family=Lato&outline_colour=000000&coffee_colour=FFDD00" alt="Buy me a coffee" /></a>
