use std::{env, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    lalrpop::Configuration::new()
        .emit_rerun_directives(true)
        .process_current_dir()?;
    println!("cargo:rerun-if-changed=native/xml_abi.c");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("OUT_DIR is unavailable")?);
    let cflags = Command::new("pkg-config")
        .args(["--cflags", "libxml-2.0"])
        .output()?;
    if !cflags.status.success() {
        return Err("pkg-config could not locate libxml-2.0".into());
    }
    let object = out.join("xml_abi.o");
    let mut cc = Command::new(env::var_os("CC").unwrap_or_else(|| "cc".into()));
    cc.args(["-c", "native/xml_abi.c", "-o"]).arg(&object);
    cc.args(String::from_utf8(cflags.stdout)?.split_whitespace());
    let status = cc.status()?;
    if !status.success() {
        return Err("failed to compile libxml2 ABI shim".into());
    }
    let archive = out.join("libxml_abi.a");
    if !Command::new("ar")
        .arg("crus")
        .arg(&archive)
        .arg(&object)
        .status()?
        .success()
    {
        return Err("failed to archive libxml2 ABI shim".into());
    }
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=xml_abi");
    println!("cargo:rustc-link-lib=xml2");
    Ok(())
}
