use std::{env, fs, path::PathBuf};

fn windows_resources(out: &std::path::Path) {
    use std::process::Command;
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/embervale.ico");
    println!("cargo:rerun-if-env-changed=RC");
    let msvc = env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let tool = env::var_os("RC").unwrap_or_else(|| if msvc { "rc.exe" } else { "windres" }.into());
    let rc = out.join("embervale.rc");
    let obj = out.join(if msvc { "embervale.res" } else { "embervale.o" });
    let icon = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/embervale.ico");
    let icon = icon.to_string_lossy().replace('\\', "/");
    let version = env!("CARGO_PKG_VERSION");
    let numbers = format!(
        "{},{},{},0",
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH")
    );
    fs::write(
        &rc,
        format!(
            r#"1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {numbers}
PRODUCTVERSION {numbers}
FILEOS 0x40004
FILETYPE 1
BEGIN
 BLOCK "StringFileInfo"
 BEGIN
  BLOCK "040904B0"
  BEGIN
   VALUE "FileDescription", "Embervale"
   VALUE "ProductName", "Embervale"
   VALUE "OriginalFilename", "Embervale.exe"
   VALUE "FileVersion", "{version}"
   VALUE "ProductVersion", "{version}"
  END
 END
 BLOCK "VarFileInfo"
 BEGIN
  VALUE "Translation", 0x409, 1200
 END
END
"#
        ),
    )
    .expect("Write Embervale resources");
    let mut cmd = Command::new(tool);
    if msvc {
        cmd.args(["/nologo", "/fo"]).arg(&obj).arg(&rc);
    } else {
        cmd.arg("-i").arg(&rc).args(["-O", "coff", "-o"]).arg(&obj);
    }
    match cmd.status() {
        Ok(status) if status.success()=>println!("cargo:rustc-link-arg={}",obj.display()),
        Err(e) if e.kind()==std::io::ErrorKind::NotFound && env::var_os("EMBER_REQUIRE_SKINS").is_none()=>{
            println!("cargo:warning=Windows resource compiler missing, set RC for an Explorer icon");
        },
        other=>panic!("Failed to compile Windows resources. Set RC to rc.exe (MSVC) or windres (GNU). {other:?}"),
    }
}

fn main() {
    println!("cargo:rerun-if-env-changed=EMBER_LIBS");
    if let Ok(path) = env::var("EMBER_LIBS") {
        println!("cargo:rustc-link-search=native={path}");
    }
    println!("cargo:rustc-check-cfg=cfg(skinned)");
    println!("cargo:rerun-if-env-changed=EMBER_REQUIRE_SKINS");
    let pack = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("rigs");
    println!("cargo:rerun-if-changed={}", pack.display());
    let dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    windows_resources(&dir);
    if std::path::Path::new("rigs/clips.json").exists() {
        println!("cargo:rustc-cfg=skinned");
        let mut entries = String::new();
        for file in fs::read_dir("rigs").unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_some_and(|e| e == "png") {
                entries.push_str(&format!(
                    "{:?} => Some(include_bytes!({:?}).as_slice()),",
                    path.file_name().unwrap(),
                    path.canonicalize().unwrap()
                ));
            }
        }
        fs::write(
            dir.join("skins.rs"),
            format!("match name {{ {entries} _ => None }}"),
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
