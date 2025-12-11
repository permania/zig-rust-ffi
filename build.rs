use std::env;
use std::path::Path;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=zig-part/src/add.zig");

    let out_dir = env::var("OUT_DIR").unwrap();
    let profile = env::var("PROFILE").unwrap();
    let lib_path = Path::new(&out_dir);
    let status = Command::new("zig")
        .arg("build")
        .arg("--prefix")
        .arg(lib_path.to_str().unwrap())
        .arg(if profile == "release" {
            "-Doptimize=ReleaseFast"
        } else {
            "-Doptimize=Debug"
        })
        .current_dir("zig-part")
        .status()
        .expect("Failed to run Zig");

    assert!(status.success());

    println!("cargo:rustc-link-search={}/lib", out_dir);
    println!("cargo:rustc-link-lib=static=add");
}
