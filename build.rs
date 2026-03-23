// crates/jlibs/build.rs
// Compiles HLSL shaders to .cso bytecode at build time using fxc.exe.
// The compiled bytecode is written to OUT_DIR and embedded by render.rs
// via include_bytes!.
//
// fxc.exe ships with the Windows SDK. We search:
//   1. FXC env var (override)
//   2. Windows SDK installs under C:\Program Files (x86)\Windows Kits\10\bin\*\x64\fxc.exe
//   3. PATH fallback

use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // Only run on Windows — Linux builds don't need D3D shaders.
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" {
        return;
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR not set"));
    let shader_dir = Path::new("src/windows/shaders");

    // Tell Cargo to re-run this script if any shader source changes.
    println!("cargo:rerun-if-changed=src/windows/shaders/world_vs.hlsl");
    println!("cargo:rerun-if-changed=src/windows/shaders/world_ps.hlsl");
    println!("cargo:rerun-if-changed=build.rs");

    let fxc = find_fxc();

    compile_shader(&fxc, &shader_dir.join("world_vs.hlsl"), "vs_5_0", "main",
                   &out_dir.join("world_vs.cso"));
    compile_shader(&fxc, &shader_dir.join("world_ps.hlsl"), "ps_5_0", "main",
                   &out_dir.join("world_ps.cso"));
}

fn compile_shader(fxc: &Path, src: &Path, profile: &str, entry: &str, out: &Path) {
    if !src.exists() {
        // Shader source doesn't exist yet — silently skip so cargo check still
        // passes before the shaders are written.  render.rs guards on empty slices.
        println!("cargo:warning=Shader source not found: {} — skipping compilation", src.display());
        // Write an empty file so include_bytes! doesn't fail.
        std::fs::write(out, b"").expect("failed to write empty shader stub");
        return;
    }

    let status = Command::new(fxc)
        .args([
            "/nologo",
            "/T", profile,
            "/E", entry,
            "/Fo", out.to_str().unwrap(),
            src.to_str().unwrap(),
        ])
        .status()
        .unwrap_or_else(|e| panic!("Failed to run fxc ({}): {}", fxc.display(), e));

    if !status.success() {
        panic!("fxc failed compiling {} — see output above", src.display());
    }

    println!("cargo:warning=Compiled shader: {} → {}", src.display(), out.display());
}

fn find_fxc() -> PathBuf {
    // 1. Explicit override
    if let Ok(path) = std::env::var("FXC") {
        let p = PathBuf::from(path);
        if p.exists() { return p; }
    }

    // 2. Search Windows SDK bin directories newest-first
    let sdk_root = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if sdk_root.exists() {
        // Collect version dirs (e.g. 10.0.22621.0) and sort descending
        let mut versions: Vec<PathBuf> = std::fs::read_dir(&sdk_root)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort_by(|a, b| b.file_name().cmp(&a.file_name()));

        for ver in versions {
            let candidate = ver.join("x64").join("fxc.exe");
            if candidate.exists() {
                return candidate;
            }
        }
    }

    // 3. Assume it's on PATH
    PathBuf::from("fxc.exe")
}
