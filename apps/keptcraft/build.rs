//! Embeds the Windows application manifest. Its per-monitor DPI awareness must hold from
//! process start: screens are captured before winit opens a window (which would opt in
//! later), and a DPI-unaware process gets scaled-down coordinates and partial captures.

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        embed_manifest::embed_manifest(embed_manifest::new_manifest("KeptCraft.KeptCraft"))?;
        if let Some(icon) = std::env::var_os("KEPTCRAFT_ICON") {
            let rc = std::env::var_os("KEPTCRAFT_RC").ok_or("KEPTCRAFT_RC is required with KEPTCRAFT_ICON")?;
            let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?);
            let script = out.join("keptcraft-icon.rc");
            let resource = out.join("keptcraft-icon.res");
            let icon = std::path::PathBuf::from(icon);
            let icon_path = icon.display().to_string().replace('\\', "\\\\");
            std::fs::write(&script, format!("#define IDI_ICON1 101\nIDI_ICON1 ICON \"{icon_path}\"\n"))?;
            let status = std::process::Command::new(rc).arg("/nologo").arg("/fo").arg(&resource).arg(&script).status()?;
            if !status.success() {
                return Err(format!("Windows resource compiler failed with {status}").into());
            }
            println!("cargo:rustc-link-arg={}", resource.display());
            println!("cargo:rerun-if-changed={}", icon.display());
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=KEPTCRAFT_ICON");
    println!("cargo:rerun-if-env-changed=KEPTCRAFT_RC");
    Ok(())
}
