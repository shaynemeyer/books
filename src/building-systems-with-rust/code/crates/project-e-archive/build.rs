fn main() {
    println!("cargo::rerun-if-env-changed=CARGO_FEATURE_SYSTEM_ZSTD");
    println!(
        "cargo::rustc-check-cfg=cfg(archive_link_mode, values(\"bundled-static\", \"system-dynamic\"))"
    );

    if std::env::var_os("CARGO_FEATURE_SYSTEM_ZSTD").is_some() {
        println!("cargo::rustc-cfg=archive_link_mode=\"system-dynamic\"");
    } else {
        println!("cargo::rustc-cfg=archive_link_mode=\"bundled-static\"");
    }
}
