fn main() {
    println!("cargo:rerun-if-changed=c/ffi_lab.h");
    println!("cargo:rerun-if-changed=c/ffi_lab.c");

    cc::Build::new()
        .file("c/ffi_lab.c")
        .include("c")
        .warnings(true)
        .compile("ffi_lab");
}
