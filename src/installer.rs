//! Installs the binary and updates the PATH.

#[cfg(windows)]
use anyhow::bail;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

#[cfg(not(windows))]
const PROFILE_MARKER: &str = "# >>> ruconvert >>>";
#[cfg(not(windows))]
const PROFILE_MARKER_END: &str = "# <<< ruconvert <<<";

pub struct InstallOptions {
    pub dir: Option<PathBuf>,
    pub dry_run: bool,
}

pub struct InstallReport {
    pub source_binary: PathBuf,
    pub install_dir: PathBuf,
    pub binary_path: PathBuf,
    pub binary_copied: bool,
    pub path_updated: bool,
    pub path_persisted_in: String,
}

pub fn binary_name() -> &'static str {
    if cfg!(windows) { "ruconvert.exe" } else { "ruconvert" }
}

pub fn default_install_dir() -> Result<PathBuf> {
    #[cfg(windows)]
    {
        if let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(local).join("ruconvert").join("bin"));
        }
    }

    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .context("Unable to determine the user home directory")?;
    Ok(PathBuf::from(home).join(".local").join("bin"))
}

pub fn install(options: &InstallOptions) -> Result<InstallReport> {
    let source_binary = std::env::current_exe().context("Failed to locate the running ruconvert executable")?;
    let install_dir = match &options.dir {
        Some(dir) => dir.clone(),
        None => default_install_dir()?,
    };
    let binary_path = install_dir.join(binary_name());

    if !options.dry_run {
        fs::create_dir_all(&install_dir)
            .with_context(|| format!("Failed to create install directory: {}", install_dir.display()))?;
    }

    let mut binary_copied = false;
    if !is_same_file(&source_binary, &binary_path) {
        if !options.dry_run {
            copy_binary(&source_binary, &binary_path)?;
        }
        binary_copied = true;
    }

    let (path_updated, path_persisted_in) = if options.dry_run {
        path_status(&install_dir)?
    } else {
        ensure_on_path(&install_dir)?
    };

    Ok(InstallReport {
        source_binary,
        install_dir,
        binary_path,
        binary_copied,
        path_updated,
        path_persisted_in,
    })
}

pub struct UninstallReport {
    pub install_dir: PathBuf,
    pub binary_path: PathBuf,
    pub binary_removed: bool,
    pub path_updated: bool,
    pub path_persisted_in: String,
}

pub fn uninstall(options: &InstallOptions) -> Result<UninstallReport> {
    let install_dir = match &options.dir {
        Some(dir) => dir.clone(),
        None => default_install_dir()?,
    };
    let binary_path = install_dir.join(binary_name());

    let binary_removed = if binary_path.exists() {
        if !options.dry_run {
            fs::remove_file(&binary_path).with_context(|| format!("Failed to remove {}", binary_path.display()))?;
        }
        true
    } else {
        false
    };

    let (path_updated, path_persisted_in) = if options.dry_run {
        path_remove_status(&install_dir)?
    } else {
        remove_from_path(&install_dir)?
    };

    Ok(UninstallReport {
        install_dir,
        binary_path,
        binary_removed,
        path_updated,
        path_persisted_in,
    })
}

pub fn is_debug_artifact(path: &Path) -> bool {
    path.components()
        .any(|c| c.as_os_str().to_string_lossy().eq_ignore_ascii_case("debug"))
}

fn is_same_file(left: &Path, right: &Path) -> bool {
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

fn copy_binary(source: &Path, target: &Path) -> Result<()> {
    fs::copy(source, target).with_context(|| {
        format!(
            "Failed to copy {} to {} (close any running ruconvert instance first)",
            source.display(),
            target.display()
        )
    })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(target, fs::Permissions::from_mode(0o755))
            .with_context(|| format!("Failed to make {} executable", target.display()))?;
    }

    Ok(())
}

#[cfg(windows)]
fn normalize_entry(entry: &str) -> String {
    entry.trim().trim_end_matches(['\\', '/']).to_ascii_lowercase()
}

#[cfg(windows)]
const ENV_KEY: &str = r"HKCU\Environment";

#[cfg(windows)]
fn reg_output() -> Option<String> {
    use std::process::Command;

    let output = Command::new("reg")
        .args(["query", ENV_KEY, "/v", "PATH"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}

#[cfg(windows)]
fn registry_path_value() -> Option<String> {
    let text = reg_output()?;
    for line in text.lines() {
        let mut rest = line.trim_start();
        if !rest.starts_with("PATH") {
            continue;
        }
        rest = rest["PATH".len()..].trim_start();
        let kind = rest.strip_prefix("REG_")?;
        let value = kind[kind.find(char::is_whitespace).unwrap_or(kind.len())..].trim();
        if !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

#[cfg(windows)]
fn user_path_contains(dir: &Path) -> bool {
    registry_path_value()
        .map(|value| {
            value
                .split(';')
                .any(|entry| normalize_entry(entry) == normalize_entry(&dir.to_string_lossy()))
        })
        .unwrap_or(false)
}

#[cfg(windows)]
fn path_status(dir: &Path) -> Result<(bool, String)> {
    Ok((!user_path_contains(dir), "HKCU\\Environment PATH".to_string()))
}

#[cfg(windows)]
fn ensure_on_path(dir: &Path) -> Result<(bool, String)> {
    use std::process::Command;

    let store = "HKCU\\Environment PATH".to_string();
    if user_path_contains(dir) {
        return Ok((false, store));
    }

    let dir = dir.display().to_string();
    let value = match registry_path_value() {
        Some(existing) if existing.trim().is_empty() => dir,
        Some(existing) => format!("{};{}", existing.trim_end_matches(';'), dir),
        None => dir,
    };

    let status = Command::new("reg")
        .args(["add", ENV_KEY, "/v", "PATH", "/t", "REG_EXPAND_SZ", "/d"])
        .arg(&value)
        .arg("/f")
        .status()
        .with_context(|| format!("Failed to run reg.exe to update {}", ENV_KEY))?;

    if !status.success() {
        bail!("reg.exe failed to write PATH to {}", ENV_KEY);
    }

    let _ = Command::new("rundll32")
        .args(["user32.dll,UpdatePerUserSystemParameters"])
        .spawn();

    Ok((true, store))
}

#[cfg(windows)]
fn path_remove_status(dir: &Path) -> Result<(bool, String)> {
    Ok((user_path_contains(dir), "HKCU\\Environment PATH".to_string()))
}

#[cfg(windows)]
fn remove_from_path(dir: &Path) -> Result<(bool, String)> {
    use std::process::Command;

    let store = "HKCU\\Environment PATH".to_string();
    let Some(existing) = registry_path_value() else {
        return Ok((false, store));
    };

    let kept: Vec<String> = existing
        .split(';')
        .filter(|entry| !entry.trim().is_empty())
        .filter(|entry| normalize_entry(entry) != normalize_entry(&dir.to_string_lossy()))
        .map(|entry| entry.to_string())
        .collect();

    if kept.len() == existing.split(';').filter(|entry| !entry.trim().is_empty()).count() {
        return Ok((false, store));
    }

    let value = kept.join(";");
    let status = Command::new("reg")
        .args(["add", ENV_KEY, "/v", "PATH", "/t", "REG_EXPAND_SZ", "/d"])
        .arg(&value)
        .arg("/f")
        .status()
        .with_context(|| format!("Failed to run reg.exe to update {}", ENV_KEY))?;

    if !status.success() {
        bail!("reg.exe failed to write PATH to {}", ENV_KEY);
    }

    let _ = Command::new("rundll32")
        .args(["user32.dll,UpdatePerUserSystemParameters"])
        .spawn();
    Ok((true, store))
}

#[cfg(not(windows))]
fn shell_profiles() -> Result<Vec<PathBuf>> {
    let home = std::env::var_os("HOME").context("Unable to determine the user home directory")?;
    let home = PathBuf::from(home);
    let shell = std::env::var("SHELL").unwrap_or_default();

    let mut profiles = Vec::new();
    if shell.ends_with("zsh") {
        profiles.push(home.join(".zshrc"));
    }
    if shell.ends_with("bash") || home.join(".bashrc").exists() {
        profiles.push(home.join(".bashrc"));
    }
    profiles.push(home.join(".profile"));
    if shell.ends_with("fish") {
        profiles.push(home.join(".config").join("fish").join("config.fish"));
    }
    profiles.dedup();
    Ok(profiles)
}

#[cfg(not(windows))]
fn profile_block(profile: &Path, dir: &Path) -> String {
    let dir = dir.display();
    let line = if profile.ends_with("config.fish") {
        format!("set -gx PATH \"{dir}\" $PATH")
    } else {
        format!("export PATH=\"{dir}:$PATH\"")
    };
    format!("{PROFILE_MARKER}\n{line}\n{PROFILE_MARKER_END}\n")
}

#[cfg(not(windows))]
fn strip_profile_block(text: &str) -> String {
    match (text.find(PROFILE_MARKER), text.find(PROFILE_MARKER_END)) {
        (Some(start), Some(end)) => {
            let tail = end + PROFILE_MARKER_END.len();
            let tail = match text[tail..].find('\n') {
                Some(offset) => tail + offset + 1,
                None => text.len(),
            };
            let mut stripped = String::with_capacity(text.len());
            stripped.push_str(&text[..start]);
            stripped.push_str(&text[tail..]);
            stripped
        }
        _ => text.to_string(),
    }
}

#[cfg(not(windows))]
fn path_status(dir: &Path) -> Result<(bool, String)> {
    let profiles = shell_profiles()?;
    let mut missing = false;
    for profile in &profiles {
        let existing = fs::read_to_string(profile).unwrap_or_default();
        let mut candidate = strip_profile_block(&existing);
        if !candidate.is_empty() && !candidate.ends_with('\n') {
            candidate.push('\n');
        }
        candidate.push_str(&profile_block(profile, dir));
        if candidate != existing {
            missing = true;
        }
    }
    let store = profiles
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Ok((missing, store))
}

#[cfg(not(windows))]
fn ensure_on_path(dir: &Path) -> Result<(bool, String)> {
    let profiles = shell_profiles()?;
    let mut updated_any = false;
    for profile in &profiles {
        let existing = fs::read_to_string(profile).unwrap_or_default();
        let mut updated = strip_profile_block(&existing);
        if !updated.is_empty() && !updated.ends_with('\n') {
            updated.push('\n');
        }
        updated.push_str(&profile_block(profile, dir));

        if updated != existing {
            if let Some(parent) = profile.parent() {
                fs::create_dir_all(parent)
                    .with_context(|| format!("Failed to create profile directory: {}", parent.display()))?;
            }
            fs::write(profile, updated)
                .with_context(|| format!("Failed to update shell profile: {}", profile.display()))?;
            updated_any = true;
        }
    }

    let store = profiles
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Ok((updated_any, store))
}

#[cfg(not(windows))]
fn path_remove_status(dir: &Path) -> Result<(bool, String)> {
    let profiles = shell_profiles()?;
    let mut present = false;
    for profile in &profiles {
        let existing = fs::read_to_string(profile).unwrap_or_default();
        if strip_profile_block(&existing) != existing {
            present = true;
        }
    }
    let store = profiles
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Ok((present, store))
}

#[cfg(not(windows))]
fn remove_from_path(_dir: &Path) -> Result<(bool, String)> {
    let profiles = shell_profiles()?;
    let mut updated_any = false;
    for profile in &profiles {
        let existing = fs::read_to_string(profile).unwrap_or_default();
        let updated = strip_profile_block(&existing);
        if updated != existing {
            fs::write(profile, updated)
                .with_context(|| format!("Failed to update shell profile: {}", profile.display()))?;
            updated_any = true;
        }
    }
    let store = profiles
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Ok((updated_any, store))
}
