use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=geo_abi.c");
    println!("cargo:rustc-link-lib=maxminddb");
    println!("cargo:rustc-link-lib=GeoIP");
    cc::Build::new().file("geo_abi.c").compile("modsec_geo");
    println!("cargo:rerun-if-changed=geo_abi.c");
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

    let mut c_build = cc::Build::new();
    c_build
        .include(source)
        .include(".")
        .file(source.join("libinjection_sqli.c"))
        .file(source.join("libinjection_html5.c"))
        .file(source.join("libinjection_xss.c"))
        .file("detector_abi.c");
    // Keep the resolved C compiler command visible in `cargo build -vv`
    // evidence. This is the configured compiler selected by cc for this
    // target, rather than an assumed host default. Cargo/cc emits the native
    // archive link directives on the subsequent compile call.
    let compiler = c_build.get_compiler();
    println!(
        "cargo:warning=libinjection C compiler: {} {:?}",
        compiler.path().display(),
        compiler.args()
    );
    println!(
        "cargo:warning=libinjection source: vendor/libinjection/ORIGIN.md (pinned provenance); translation units: libinjection_sqli.c, libinjection_html5.c, libinjection_xss.c, detector_abi.c"
    );
    c_build.compile("libinjection");
}
