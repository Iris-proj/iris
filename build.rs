use std::process::Command;

fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    println!("cargo:rerun-if-changed=src/iris_std/iris_std.c");
    println!("cargo:rerun-if-changed=src/iris_std/iris_std.h");

    let status = Command::new("gcc")
        .args(&["-c", "-O3", "-fPIC", "src/iris_std/iris_std.c", "-o"])
        .arg(format!("{}/iris_std.o", out_dir))
        .status()
        .expect("Failed to compile iris_std.c");
    assert!(status.success());

    let status = Command::new("ar")
        .args(&["rcs", &format!("{}/libiris_std.a", out_dir), &format!("{}/iris_std.o", out_dir)])
        .status()
        .expect("Failed to create libiris_std.a");
    assert!(status.success());

    let _ = std::fs::copy(format!("{}/libiris_std.a", out_dir), "src/iris_std/libiris_std.a");

    println!("cargo:rustc-link-search=native={}", out_dir);
    println!("cargo:rustc-link-search=native=src/iris_std");
    println!("cargo:rustc-link-lib=static=iris_std");
}
