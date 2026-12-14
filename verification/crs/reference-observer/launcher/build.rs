use std::{env, path::PathBuf, process::Command};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo sets OUT_DIR"));
    let bin = out.join("reference-observer-cpp");
    let status = Command::new("c++")
        .args([
            "-std=c++17",
            "-Wall",
            "-Wextra",
            "-Wpedantic",
            "-Werror",
            "-O2",
            "../observer.cpp",
            "-o",
        ])
        .arg(&bin)
        .args([
            "-I/usr/local/include",
            "-I/usr/include/yajl",
            "-lmodsecurity",
            "-lyajl",
        ])
        .status()
        .expect("C++ compiler must be installed");
    assert!(status.success(), "reference observer compilation failed");
    println!("cargo:rustc-env=OBSERVER_BIN={}", bin.display());
    println!("cargo:rerun-if-changed=../observer.cpp");
}
