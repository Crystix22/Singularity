//! Puts our own mod inside the launcher, if it has been built (see `client/`).
use std::path::Path;
use std::{env, fs};

fn main() {
    let jar = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("../../client/fabric-26/build/libs/singularity-client-26.jar");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed={}", jar.display());
    println!("cargo:rerun-if-env-changed=SINGULARITY_BUILD");
    let found = jar.is_file();
    assert!(
        found || env::var_os("SINGULARITY_BUILD").is_none(),
        "a release needs the mod: run `gradlew build` in client/ first"
    );
    let value = if found {
        format!("Some(include_bytes!({:?}))", jar.display().to_string())
    } else {
        "None".to_owned()
    };
    let to = Path::new(&env::var("OUT_DIR").unwrap()).join("own_mod.rs");
    fs::write(to, format!("const FOR_26: Option<&[u8]> = {value};\n")).unwrap();
}
