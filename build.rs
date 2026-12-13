use std::{env, fs, path::PathBuf};

fn main() {
    if let Ok(path) = env::var("EMBER_LIBS") {
        println!("cargo:rustc-link-search=native={path}");
    }
    println!("cargo:rustc-check-cfg=cfg(skinned)");
    println!("cargo:rerun-if-env-changed=EMBER_REQUIRE_SKINS");
    let pack = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("rigs");
    println!("cargo:rerun-if-changed={}", pack.display());
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    if std::path::Path::new("rigs/clips.json").exists() {
        println!("cargo:rustc-cfg=skinned");
        let mut entries = String::new();
        for file in fs::read_dir("rigs").unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "png") {
                entries.push_str(&format!(
                    "{:?} => include_bytes!({:?}),",
                    path.file_name().unwrap(),
                    path.canonicalize().unwrap()
                ));
            }
        }
        fs::write(
            dir.join("skins.rs"),
            format!("match name {{ {entries} _ => panic!(\"missing skin\") }}"),
        )
        .unwrap();
        return;
    }
    assert!(
        env::var_os("EMBER_REQUIRE_SKINS").is_none(),
        "Run bake_rigs.py before packaging"
    );
    println!("cargo:warning=Local character pack missing, using legacy graphics");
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
