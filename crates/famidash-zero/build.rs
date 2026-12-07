// Builds the QuickNES core, the C++ side of this app.

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn have(cmd: &str) -> bool {
    Command::new(cmd)
        .arg("--version")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
}

/// A compiler for the target, or a clear reason there is none. The host
/// builds use the system clang; the device needs a musl C++ compiler.
fn cxx(target: &str) -> Option<PathBuf> {
    if let Ok(p) = env::var(format!("CXX_{}", target.replace('-', "_"))) {
        return Some(PathBuf::from(p));
    }
    if target.contains("aarch64") && target.contains("musl") {
        for name in [
            "aarch64-unknown-linux-musl-g++",
            "aarch64-linux-musl-g++",
            "musl-g++",
        ] {
            if have(name) {
                return Some(PathBuf::from(name));
            }
        }
        // The Debian and Alpine images have musl-gcc but no C++ wrapper.
        if have("musl-gcc") && have("g++") {
            let dir = PathBuf::from(env::var("OUT_DIR").ok()?);
            let wrapper = dir.join("musl-g++");
            std::fs::write(&wrapper, "#!/bin/sh\nexec musl-gcc -x c++ \"$@\"\n").ok()?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).ok()?;
            }
            return Some(wrapper);
        }
    }
    None
}

fn main() {
    let target = env::var("TARGET").unwrap();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../native/quicknes");
    let src = dir.join("nes_emu");

    let mut files: Vec<PathBuf> = std::fs::read_dir(&src)
        .expect("native/quicknes/nes_emu")
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "cpp"))
        .collect();
    files.sort();
    files.push(dir.join("quicknes.cpp"));

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .cpp_link_stdlib(None)
        .std("c++11")
        .opt_level(3)
        .warnings(false)
        .flag_if_supported("-fno-exceptions")
        .flag_if_supported("-fno-rtti")
        .flag_if_supported("-fno-threadsafe-statics")
        .flag_if_supported("-fno-use-cxa-atexit")
        .flag_if_supported("-nostdinc++")
        .include(&src)
        .include(&dir)
        .files(&files);

    if let Some(cxx) = cxx(&target) {
        build.compiler(cxx);
    } else if target.contains("aarch64") && target.contains("musl") {
        panic!(
            "famidash-zero needs a C++ compiler for {target}: install \
             aarch64-unknown-linux-musl-g++ or musl-gcc with g++"
        );
    }

    build.compile("quicknes");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed={}", src.join("mappers").display());
    println!(
        "cargo:rerun-if-changed={}",
        dir.join("quicknes.cpp").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        dir.join("quicknes.h").display()
    );
}
