// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 The Xtrude CAD Authors (see AUTHORS)
//! Windows: compile `icon.rc` so the executable carries the application icon
//! (Explorer, taskbar, Alt-Tab and shortcuts all read it from the .exe).
//! Other platforms get their icon from packaging/linux/, so this does nothing
//! there.

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=icon.rc");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=../../resources/xtrude.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let rc = rc_exe().expect(
        "rc.exe (Windows SDK resource compiler) not found: install the Windows SDK, \
         or build with a Visual Studio developer prompt on PATH",
    );
    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR")).join("xtrude-icon.res");
    let status = Command::new(&rc)
        .arg("/nologo")
        .arg(format!("/fo{}", out.display()))
        .arg("icon.rc")
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .status()
        .expect("run rc.exe");
    assert!(status.success(), "rc.exe failed: {}", rc.display());

    println!("cargo:rustc-link-arg={}", out.display());
}

/// The newest `rc.exe` of the installed Windows SDK, else one on PATH.
fn rc_exe() -> Option<PathBuf> {
    let mut roots: Vec<PathBuf> = Vec::new();
    for var in ["ProgramFiles(x86)", "ProgramFiles"] {
        if let Some(dir) = std::env::var_os(var) {
            roots.push(PathBuf::from(dir).join("Windows Kits/10/bin"));
        }
    }
    let mut best: Option<(Vec<u64>, PathBuf)> = None;
    for root in roots {
        let Ok(versions) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in versions.flatten() {
            let candidate = entry.path().join("x64/rc.exe");
            if !candidate.is_file() {
                continue;
            }
            let key: Vec<u64> = entry
                .file_name()
                .to_string_lossy()
                .split('.')
                .map(|p| p.parse().unwrap_or(0))
                .collect();
            if best.as_ref().map(|(k, _)| key > *k).unwrap_or(true) {
                best = Some((key, candidate));
            }
        }
    }
    best.map(|(_, p)| p).or_else(|| {
        let on_path = Path::new("rc.exe");
        Some(on_path.to_path_buf()).filter(|_| which_rc())
    })
}

/// Is there an `rc.exe` on PATH?
fn which_rc() -> bool {
    Command::new("rc.exe")
        .arg("/?")
        .output()
        .map(|o| o.status.success() || !o.stderr.is_empty())
        .unwrap_or(false)
}
