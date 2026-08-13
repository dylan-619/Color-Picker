use std::process::Command;
use std::env;
use std::path::PathBuf;

fn main() {
    tauri_build::build();

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let swift_dir = PathBuf::from(&manifest_dir).join("swift-plugin");
    let out_dir = env::var("OUT_DIR").unwrap();
    let target = env::var("TARGET").unwrap();

    let swift_target = if target.starts_with("aarch64") {
        "arm64-apple-macosx10.15"
    } else {
        "x86_64-apple-macosx10.15"
    };

    let status = Command::new("swiftc")
        .args(&[
            "-emit-library",
            "-static",
            "-target",
            swift_target,
            "-o",
            &format!("{}/libColorSampler.a", out_dir),
            swift_dir.join("ColorSampler.swift").to_str().unwrap(),
        ])
        .status()
        .expect("Failed to execute swiftc to build static library");

    if !status.success() {
        panic!("Failed to compile Swift plugin");
    }

    println!("cargo:rustc-link-search=native={}", out_dir);
    println!("cargo:rustc-link-lib=static=ColorSampler");

    // Add Swift toolchain search path for compatibility libraries
    if let Ok(output) = Command::new("xcode-select").arg("-p").output() {
        let xcode_path = String::from_utf8_lossy(&output.stdout);
        let xcode_path = xcode_path.trim();
        println!("cargo:rustc-link-search=native={}/Toolchains/XcodeDefault.xctoolchain/usr/lib/swift/macosx", xcode_path);
        println!("cargo:rustc-link-search=native={}/usr/lib/swift/macosx", xcode_path);
    }
    
    // Also link swiftCore just in case
    println!("cargo:rustc-link-search=native=/usr/lib/swift");

    println!("cargo:rerun-if-changed=swift-plugin/ColorSampler.swift");
}
