//! Embed the Windows icon, version info and manifest in the executable.
//!
//! Without these, Explorer and the taskbar show the generic executable icon; without the GUI
//! subsystem attribute in `main.rs`, Windows also opens a console window next to the app.

use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/kyanote-dev.ico");
    println!("cargo:rerun-if-changed=assets/kyanote.manifest");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR"));
    let icon = std::fs::canonicalize("assets/kyanote-dev.ico").expect("assets/kyanote-dev.ico");
    let manifest =
        std::fs::canonicalize("assets/kyanote.manifest").expect("assets/kyanote.manifest");
    let version = std::env::var("CARGO_PKG_VERSION").expect("CARGO_PKG_VERSION");
    let mut parts = version
        .split('.')
        .map(|part| part.parse::<u32>().unwrap_or(0));
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);

    let rc = format!(
        r#"1 ICON "{icon}"
1 24 "{manifest}"
1 VERSIONINFO
FILEVERSION {major},{minor},{patch},0
PRODUCTVERSION {major},{minor},{patch},0
FILEOS 0x40004
FILETYPE 0x1
BEGIN
  BLOCK "StringFileInfo"
  BEGIN
    BLOCK "040904B0"
    BEGIN
      VALUE "CompanyName", "Kyanote Dev"
      VALUE "FileDescription", "Kyanote Dev"
      VALUE "FileVersion", "{version}"
      VALUE "InternalName", "KyanoteDev"
      VALUE "LegalCopyright", "Kyanote Dev"
      VALUE "OriginalFilename", "Kyanote-Dev.exe"
      VALUE "ProductName", "Kyanote Dev"
      VALUE "ProductVersion", "{version}"
    END
  END
  BLOCK "VarFileInfo"
  BEGIN
    VALUE "Translation", 0x409, 1200
  END
END
"#,
        icon = icon.display(),
        manifest = manifest.display(),
        major = major,
        minor = minor,
        patch = patch,
        version = version,
    );

    let rc_path = out.join("kyanote.rc");
    std::fs::write(&rc_path, rc).expect("write kyanote.rc");
    embed_resource::compile(&rc_path, embed_resource::NONE)
        .manifest_required()
        .expect("embed Windows resources");
}
