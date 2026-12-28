//! Puts the icon, name and version into Singularity.exe, where Windows looks for them.
use std::env;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/icon/singularity.ico");
    println!("cargo:rerun-if-env-changed=SINGULARITY_BUILD");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let part = |name: &str| -> u64 {
        env::var(name)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    };
    // The same numbers as the release, or 0 at the end for a home build
    let (major, minor, build) = (
        part("CARGO_PKG_VERSION_MAJOR"),
        part("CARGO_PKG_VERSION_MINOR"),
        part("SINGULARITY_BUILD"),
    );
    let number = major << 48 | minor << 32 | build << 16;
    let words = format!("{major}.{minor}.{build}");
    winresource::WindowsResource::new()
        .set_icon("../../assets/icon/singularity.ico")
        .set("ProductName", "Singularity")
        .set("FileDescription", "Singularity")
        .set("OriginalFilename", "Singularity.exe")
        .set("ProductVersion", &words)
        .set("FileVersion", &words)
        .set_version_info(winresource::VersionInfo::PRODUCTVERSION, number)
        .set_version_info(winresource::VersionInfo::FILEVERSION, number)
        .compile()
        .expect("could not add the icon to the EXE");
}
