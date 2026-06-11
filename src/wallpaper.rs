use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

use crate::config::{self, SERVICE_NAMES};

#[derive(Default, Serialize, Deserialize)]
struct State {
    last_assigned: Option<PathBuf>,
}

/// Pick a pseudo-random image from any provider directory.
#[allow(dead_code)]
pub fn pick_random() -> Result<PathBuf> {
    let images = pool()?;

    if images.is_empty() {
        bail!("No wallpapers available. Add search terms with `osxwallpapers terms <term>`.");
    }

    let idx = (SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .context("system time error")?
        .subsec_nanos() as usize)
        % images.len();

    Ok(images[idx].clone())
}

pub fn pool() -> Result<Vec<PathBuf>> {
    Ok(SERVICE_NAMES
        .iter()
        .filter_map(|name| config::service_dir(name).ok())
        .flat_map(|dir| {
            std::fs::read_dir(dir)
                .into_iter()
                .flatten()
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| {
                    matches!(
                        p.extension()
                            .and_then(|e| e.to_str())
                            .map(|e| e.to_ascii_lowercase())
                            .as_deref(),
                        Some("jpg" | "jpeg" | "png" | "webp")
                    )
                })
                .collect::<Vec<_>>()
        })
        .collect())
}

/// Returns true if all provider directories are empty or do not exist yet.
pub fn pool_is_empty() -> bool {
    pool().map(|images| images.is_empty()).unwrap_or(true)
}

/// Set every currently exposed macOS desktop/display to a random wallpaper.
pub fn set_random_across_desktops() -> Result<Vec<PathBuf>> {
    let images = pool()?;
    if images.is_empty() {
        bail!("No wallpapers available. Add search terms with `osxwallpapers terms <term>`.");
    }

    let desktop_count = desktop_count().unwrap_or(1).max(1);
    let mut assigned = Vec::with_capacity(desktop_count);

    for idx in 0..desktop_count {
        let path = images[(random_seed() + idx) % images.len()].clone();
        set_desktop(idx + 1, &path)?;
        save_last_assigned(&path)?;
        assigned.push(path);
    }

    Ok(assigned)
}

/// Apply one wallpaper to all currently exposed macOS desktops/displays.
#[allow(dead_code)]
pub fn set(path: &Path) -> Result<()> {
    let escaped = applescript_string(&path.to_string_lossy());
    let script = format!(
        r#"tell application "System Events"
    repeat with d in desktops
        set picture of d to POSIX file "{escaped}"
    end repeat
end tell"#
    );
    run_osascript(&script).context("failed to set wallpaper with osascript")?;
    save_last_assigned(path)?;
    Ok(())
}

pub fn active_or_last_wallpaper() -> Result<Option<PathBuf>> {
    if let Some(active) = active_desktop_wallpaper()? {
        if is_managed_wallpaper(&active) {
            return Ok(Some(active));
        }
    }

    Ok(load_state()?.last_assigned.filter(|path| path.exists()))
}

pub fn delete_active_or_last_wallpaper() -> Result<Option<PathBuf>> {
    let Some(path) = active_or_last_wallpaper()? else {
        return Ok(None);
    };

    if path.exists() {
        std::fs::remove_file(&path)
            .with_context(|| format!("failed to delete {}", path.display()))?;
    }

    Ok(Some(path))
}

pub fn show_current_info_dialog() -> Result<()> {
    let Some(path) = active_or_last_wallpaper()? else {
        show_dialog(
            "Wallpaper Info",
            "No current osxwallpapers image was found.",
        )?;
        return Ok(());
    };

    show_info_dialog(&path)
}

pub fn show_info_dialog(path: &Path) -> Result<()> {
    let message = info_text(path)?;
    show_dialog("Wallpaper Info", &message)
}

fn set_desktop(index: usize, path: &Path) -> Result<()> {
    let escaped = applescript_string(&path.to_string_lossy());
    let script = format!(
        r#"tell application "System Events"
    if (count of desktops) >= {index} then
        set picture of desktop {index} to POSIX file "{escaped}"
    end if
end tell"#
    );
    run_osascript(&script).context("failed to set desktop wallpaper")
}

fn desktop_count() -> Result<usize> {
    let output = osascript_output(
        r#"tell application "System Events"
    count of desktops
end tell"#,
    )?;
    Ok(output.trim().parse::<usize>().unwrap_or(1))
}

fn active_desktop_wallpaper() -> Result<Option<PathBuf>> {
    let scripts = [
        r#"tell application "System Events"
    POSIX path of (picture of current desktop as alias)
end tell"#,
        r#"tell application "System Events"
    POSIX path of (picture of desktop 1 as alias)
end tell"#,
    ];

    for script in scripts {
        if let Ok(output) = osascript_output(script) {
            let trimmed = output.trim();
            if !trimmed.is_empty() {
                return Ok(Some(PathBuf::from(trimmed)));
            }
        }
    }

    Ok(None)
}

fn is_managed_wallpaper(path: &Path) -> bool {
    let Ok(base) = config::base_dir() else {
        return false;
    };
    path.starts_with(base)
}

fn info_text(path: &Path) -> Result<String> {
    let base_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("Unknown");
    let provider = path
        .parent()
        .and_then(|parent| parent.file_name())
        .and_then(|name| name.to_str())
        .unwrap_or("Unknown");
    let (width, height) = image::image_dimensions(path)
        .with_context(|| format!("failed to read image dimensions for {}", path.display()))?;
    let downloaded = downloaded_at(path)?;

    Ok(format!(
        "Base name: {base_name}\nImage size: {width} x {height}\nProvider: {provider}\nDownloaded: {downloaded}"
    ))
}

fn downloaded_at(path: &Path) -> Result<String> {
    let metadata = std::fs::metadata(path)?;
    let time = metadata
        .created()
        .or_else(|_| metadata.modified())
        .unwrap_or(SystemTime::UNIX_EPOCH);

    Ok(humantime::format_rfc3339_seconds(time).to_string())
}

fn show_dialog(title: &str, message: &str) -> Result<()> {
    let title = applescript_string(title);
    let message = applescript_string(message);
    let script = format!(r#"display dialog "{message}" with title "{title}" buttons {{"OK"}}"#);

    match run_osascript(&script) {
        Ok(()) => Ok(()),
        Err(e) if cfg!(not(target_os = "macos")) => {
            println!("{message}");
            eprintln!("{e}");
            Ok(())
        }
        Err(e) => Err(e),
    }
}

fn save_last_assigned(path: &Path) -> Result<()> {
    let mut state = load_state().unwrap_or_default();
    state.last_assigned = Some(path.to_path_buf());
    let text = serde_json::to_string_pretty(&state)?;
    std::fs::write(config::state_path()?, text)?;
    Ok(())
}

fn load_state() -> Result<State> {
    let path = config::state_path()?;
    if !path.exists() {
        return Ok(State::default());
    }
    let text = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&text).unwrap_or_default())
}

fn random_seed() -> usize {
    SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .subsec_nanos() as usize
}

fn applescript_string(value: &str) -> String {
    value.replace('\\', "\\\\").replace('"', "\\\"")
}

fn osascript_output(script: &str) -> Result<String> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .context("failed to run osascript")?;

    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run_osascript(script: &str) -> Result<()> {
    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .context("failed to run osascript")?;

    if !output.status.success() {
        bail!("{}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(())
}
