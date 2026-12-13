use std::{env, fs, path::PathBuf};

fn main() {
    if let Ok(path) = env::var("EMBER_LIBS") {
        println!("cargo:rustc-link-search=native={path}");
    }
    // Local animation bake is packaged inside the game. Keep source FBXs out of Git.
    println!("cargo:rerun-if-changed=motion.json");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("motion.json");
    let bytes = match fs::read("motion.json") {
        Ok(data) => data,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(e) => panic!("Cannot read animation bake: {e}"),
    };
    fs::write(out, bytes).unwrap();
}
