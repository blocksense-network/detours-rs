use std::{env, fs::{self}, path::PathBuf, process::Command};

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let lib_dir = manifest_dir.join("lib");
    if !lib_dir.join("detours.lib").exists()
    {
        Command::new("nmake")
        .arg("clean")
        .current_dir("detours")
        .status()
        .expect("You need to open Command Tools Command for VS 2022");
    Command::new("nmake")
        .current_dir("detours/src")
        .status()
        .unwrap();
        
        fs::create_dir(&lib_dir).unwrap_or(());

        let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
        let detours_lib_dir = match target_arch.as_str() {
            "x86_64" => "lib.x64",
            "x86" => "lib.x86",
            "arm" => "lib.arm",
            "aarch64" => "lib.arm64",
            _ => "lib.x64",
        };
        let detours_lib = manifest_dir.join("detours").join(detours_lib_dir).join("detours.lib");
        let target_lib = lib_dir.join("detours.lib");
        fs::rename(&detours_lib, &target_lib)
            .expect("Move detours.lib to lib folder.");
        
        Command::new("nmake")
        .arg("realclean")
        .current_dir("detours/src")
        .status()
        .unwrap();
        Command::new("nmake")
        .arg("clean")
        .current_dir("detours/src")
        .status()
        .unwrap();
    }

    println!("cargo:rustc-link-search=native={}", lib_dir.display());
    println!("cargo:rustc-link-lib=static=detours");
}
