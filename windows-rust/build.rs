// Puts the icon, the manifest (per-monitor DPI, no admin) and the version details into LedSync.exe.
use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=res");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("ledsync.res.o");
    let ver = env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts = ver.split('.');
    let (major, minor) = (parts.next().unwrap_or("1"), parts.next().unwrap_or("0"));
    let windres = env::var("WINDRES").unwrap_or_else(|_| "x86_64-w64-mingw32-windres".into());
    let ok = Command::new(windres)
        .current_dir("res")
        .args(["ledsync.rc", "-O", "coff", "-o"])
        .arg(&out)
        .arg(format!("-DVER_MAJOR={major}"))
        .arg(format!("-DVER_MINOR={minor}"))
        .arg(format!("-DVER_STRING=\\\"{major}.{minor}\\\""))
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !ok {
        panic!("windres failed: install mingw-w64 to build for Windows");
    }
    println!("cargo:rustc-link-arg-bins={}", out.display());
}
