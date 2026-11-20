use anyhow::Result;

#[cfg(windows)]
use std::path::{Path, PathBuf};
#[cfg(windows)]
use std::process::Command;

#[cfg(windows)]
use crate::formats::{all_families, compressible, conversion_targets};
#[cfg(windows)]
use crate::installer::default_install_dir;

#[cfg(not(windows))]
use crate::formats::{all_families, compressible};

#[cfg(windows)]
const LAUNCHER_NAME: &str = "ruconvert-menu.vbs";

#[cfg(windows)]
const REG_ROOT: &str = r"HKCU\Software\Classes\SystemFileAssociations";

#[cfg(windows)]
pub fn install() -> Result<()> {
    let binary = menu_binary()?;
    let launcher = write_launcher(&binary)?;
    let binary_text = binary.display().to_string();

    let mut registered = 0usize;
    for family in all_families() {
        for ext in family.extensions {
            let key = format!(r"{REG_ROOT}\.{ext}\shell\RuConvert");
            reg_add(&key, None, "RuConvert")?;
            reg_add(&key, Some("MUIVerb"), "RuConvert")?;
            reg_add(&key, Some("Icon"), &binary_text)?;
            reg_add(&key, Some("SubCommands"), "")?;

            if compressible(ext) {
                let compress_key = format!(r"{key}\shell\compress");
                let command = format!(
                    "wscript.exe //B //Nologo \"{}\" compress \"%1\"",
                    launcher.display()
                );
                reg_add(&compress_key, None, "Compress")?;
                reg_add(&format!(r"{compress_key}\command"), None, &command)?;
            }

            let targets = conversion_targets(ext);
            if !targets.is_empty() {
                let convert_key = format!(r"{key}\shell\convert");
                reg_add(&convert_key, None, "Convert to")?;
                reg_add(&convert_key, Some("MUIVerb"), "Convert to (max quality)")?;
                reg_add(&convert_key, Some("SubCommands"), "")?;

                for target in targets {
                    let target_key = format!(r"{convert_key}\shell\{}", target.format);
                    let command = format!(
                        "wscript.exe //B //Nologo \"{}\" convert \"%1\" {}",
                        launcher.display(),
                        target.format
                    );
                    reg_add(&target_key, None, target.label)?;
                    reg_add(&format!(r"{target_key}\command"), None, &command)?;
                }
            }

            registered += 1;
        }
    }

    println!("[OK] Registered RuConvert in the Explorer context menu for {registered} file types.");
    println!("  Binary:   {}", binary.display());
    println!("  Launcher: {}", launcher.display());
    println!("Right-click a supported file to convert or compress it.");
    Ok(())
}

#[cfg(not(windows))]
pub fn install() -> Result<()> {
    println!("Explorer context menu integration is Windows-only.");
    println!("On Linux, context menus are provided by the desktop file manager:");
    println!("  - Nautilus: ~/.local/share/nautilus/scripts");
    println!("  - Dolphin:  ~/.local/share/kio/servicemenus");
    println!("  - Thunar:   custom actions");
    println!("Use the CLI instead, for example:");
    println!("  ruconvert convert <file> -f <format>");
    println!("  ruconvert compress <file>");

    let mut compressible_extensions = Vec::new();
    for family in all_families() {
        for ext in family.extensions {
            if compressible(ext) {
                compressible_extensions.push(*ext);
            }
        }
    }
    println!(
        "Compression is supported for: {}",
        compressible_extensions.join(", ")
    );
    Ok(())
}

#[cfg(windows)]
pub fn remove() -> Result<()> {
    let mut removed = 0usize;
    for family in all_families() {
        for ext in family.extensions {
            let key = format!(r"{REG_ROOT}\.{ext}\shell\RuConvert");
            if reg_delete(&key)? {
                removed += 1;
            }
        }
    }

    let launcher = launcher_path()?;
    if launcher.exists() {
        std::fs::remove_file(&launcher)?;
    }

    println!("[OK] Removed RuConvert from the Explorer context menu ({removed} file types).");
    Ok(())
}

#[cfg(not(windows))]
pub fn remove() -> Result<()> {
    println!("Explorer context menu integration is Windows-only. Nothing to remove.");
    Ok(())
}

#[cfg(windows)]
fn menu_binary() -> Result<PathBuf> {
    Ok(std::env::current_exe()?)
}

#[cfg(windows)]
fn launcher_path() -> Result<PathBuf> {
    let bin_dir = default_install_dir()?;
    let parent = bin_dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| bin_dir.clone());
    Ok(parent.join(LAUNCHER_NAME))
}

#[cfg(windows)]
fn write_launcher(binary: &Path) -> Result<PathBuf> {
    let path = launcher_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let binary_text = binary.display().to_string().replace('"', "");
    let script = format!(
        r#"Set shell = CreateObject("WScript.Shell")
Set fso = CreateObject("Scripting.FileSystemObject")
exe = "{binary_text}"
action = WScript.Arguments(0)
file = WScript.Arguments(1)
q = Chr(34)
args = q & exe & q & " " & action & " " & q & file & q
If WScript.Arguments.Count > 2 Then
    args = args & " -f " & WScript.Arguments(2)
End If
If Not fso.FileExists(file) Then
    MsgBox "File not found:" & vbCrLf & file, 16, "RuConvert"
    WScript.Quit 1
End If
code = shell.Run(args, 0, True)
If code <> 0 Then
    MsgBox "RuConvert failed to process:" & vbCrLf & file, 16, "RuConvert"
End If
"#
    );

    std::fs::write(&path, script)?;
    Ok(path)
}

#[cfg(windows)]
fn reg_add(key: &str, name: Option<&str>, value: &str) -> Result<()> {
    let mut command = Command::new("reg");
    command.arg("add").arg(key);
    match name {
        Some(name) => {
            command.arg("/v").arg(name);
        }
        None => {
            command.arg("/ve");
        }
    }
    command
        .arg("/t")
        .arg("REG_SZ")
        .arg("/d")
        .arg(value)
        .arg("/f");

    let output = command.output()?;
    if !output.status.success() {
        let error = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!("reg.exe failed for {key}: {}", error.trim());
    }
    Ok(())
}

#[cfg(windows)]
fn reg_delete(key: &str) -> Result<bool> {
    let output = Command::new("reg").args(["delete", key, "/f"]).output()?;
    if output.status.success() {
        return Ok(true);
    }

    let combined = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
    .to_lowercase();
    // key missing on first run
    if combined.contains("unable to find") {
        return Ok(false);
    }

    anyhow::bail!("reg.exe failed to delete {key}: {}", combined.trim());
}
