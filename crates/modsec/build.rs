use std::path::Path;

fn main() {
    let source = Path::new("vendor/libinjection/src");
    for file in [
        "libinjection_sqli.c",
        "libinjection_html5.c",
        "libinjection_xss.c",
        "libinjection.h",
        "libinjection_error.h",
        "libinjection_sqli.h",
        "libinjection_sqli_data.h",
        "libinjection_html5.h",
        "libinjection_xss.h",
    ] {
        println!("cargo:rerun-if-changed={}", source.join(file).display());
    }
    println!("cargo:rerun-if-changed=vendor/libinjection/COPYING");
    println!("cargo:rerun-if-changed=vendor/libinjection/ORIGIN.md");

    cc::Build::new()
        .include(source)
        .include(".")
        .file(source.join("libinjection_sqli.c"))
        .file(source.join("libinjection_html5.c"))
        .file(source.join("libinjection_xss.c"))
        .file("detector_abi.c")
        .compile("libinjection");

    cxx_build::bridge("src/header_bridge.rs")
        .file("header_index_order.cpp")
        .include(".")
        .std("c++17")
        .compile("header_bridge");
}
