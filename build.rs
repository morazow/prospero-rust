use std::env;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    let out_dir = env::var("OUT_DIR").unwrap();
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();

    // Build AsmJit FFI wrapper using CMake
    let cmake_build_dir = PathBuf::from(&out_dir).join("cmake_build");
    std::fs::create_dir_all(&cmake_build_dir).unwrap();

    let configure_output = Command::new("cmake")
        .args([
            &format!("{manifest_dir}/cpp"),
            "-DCMAKE_BUILD_TYPE=Release",
            "-DCMAKE_CXX_COMPILER=clang++",
        ])
        .current_dir(&cmake_build_dir)
        .output()
        .expect("Failed to configure CMake");

    if !configure_output.status.success() {
        panic!(
            "CMake configuration failed: {}",
            String::from_utf8_lossy(&configure_output.stderr)
        );
    }

    let build_output = Command::new("cmake")
        .args(["--build", ".", "--config", "Release"])
        .current_dir(&cmake_build_dir)
        .output()
        .expect("Failed to build with CMake");

    if !build_output.status.success() {
        panic!(
            "CMake build failed: {}",
            String::from_utf8_lossy(&build_output.stderr)
        );
    }

    // Link the built libraries
    println!(
        "cargo:rustc-link-search=native={}",
        cmake_build_dir.display()
    );
    println!(
        "cargo:rustc-link-search=native={}/asmjit",
        cmake_build_dir.display()
    );
    println!("cargo:rustc-link-lib=static=asmjit_ffi");
    println!("cargo:rustc-link-lib=static=asmjit");

    println!("cargo:rerun-if-changed=cpp/");
    println!("cargo:rerun-if-changed=libraries/");
    println!("cargo:rerun-if-changed=build.rs");
}
