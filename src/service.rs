use anyhow::{Context, Result, bail};
use std::path::PathBuf;
use std::process::Command;

use crate::config;

fn launch_agents_dir() -> Result<PathBuf> {
    let dir = dirs::home_dir()
        .context("could not resolve home directory")?
        .join("Library")
        .join("LaunchAgents");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn plist_path() -> Result<PathBuf> {
    Ok(launch_agents_dir()?.join(format!("{}.plist", config::SERVICE_LABEL)))
}

fn binary_path() -> Result<String> {
    let exe = std::env::current_exe().context("could not determine binary path")?;
    Ok(exe.to_string_lossy().into_owned())
}

fn plist_contents() -> Result<String> {
    let bin = xml_escape(&binary_path()?);
    let stdout = xml_escape(&config::stdout_log_path()?.to_string_lossy());
    let stderr = xml_escape(&config::stderr_log_path()?.to_string_lossy());

    Ok(format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{label}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{bin}</string>
    <string>daemon</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
  <key>KeepAlive</key>
  <true/>
  <key>StandardOutPath</key>
  <string>{stdout}</string>
  <key>StandardErrorPath</key>
  <string>{stderr}</string>
</dict>
</plist>
"#,
        label = config::SERVICE_LABEL
    ))
}

fn ensure_installed() -> Result<()> {
    let path = plist_path()?;
    std::fs::write(&path, plist_contents()?)?;
    println!("Installed LaunchAgent: {}", path.display());
    Ok(())
}

pub fn start() -> Result<()> {
    ensure_installed()?;
    let path = plist_path()?;
    let target = launchctl_target()?;

    let _ = launchctl(&["bootout", &target, &path.to_string_lossy()]);
    let out = launchctl(&["bootstrap", &target, &path.to_string_lossy()])?;
    if !out.status.success() {
        bail!(
            "launchctl bootstrap failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let _ = launchctl(&[
        "kickstart",
        "-k",
        &format!("{target}/{}", config::SERVICE_LABEL),
    ]);
    println!("Service started.");
    Ok(())
}

pub fn stop() -> Result<()> {
    let path = plist_path()?;
    let target = launchctl_target()?;
    let out = launchctl(&["bootout", &target, &path.to_string_lossy()])?;
    if !out.status.success() {
        bail!(
            "launchctl bootout failed:\n{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    println!("Service stopped.");
    Ok(())
}

pub fn restart() -> Result<()> {
    ensure_installed()?;
    let _ = stop();
    start()
}

pub fn status() -> Result<()> {
    let target = launchctl_target()?;
    let out = launchctl(&["print", &format!("{target}/{}", config::SERVICE_LABEL)])?;
    if out.status.success() {
        print!("{}", String::from_utf8_lossy(&out.stdout));
    } else {
        println!("Service is not loaded.");
        print!("{}", String::from_utf8_lossy(&out.stderr));
    }

    println!("\nLogs:");
    println!("stdout: {}", config::stdout_log_path()?.display());
    println!("stderr: {}", config::stderr_log_path()?.display());
    Ok(())
}

pub fn uninstall() -> Result<()> {
    let _ = stop();
    let path = plist_path()?;
    if path.exists() {
        std::fs::remove_file(&path)?;
        println!("Service uninstalled.");
    } else {
        println!("Service was not installed.");
    }
    Ok(())
}

fn launchctl(args: &[&str]) -> Result<std::process::Output> {
    Command::new("launchctl")
        .args(args)
        .output()
        .context("failed to run launchctl")
}

fn launchctl_target() -> Result<String> {
    Ok(format!("gui/{}", uid()?))
}

fn uid() -> Result<String> {
    let out = Command::new("id")
        .arg("-u")
        .output()
        .context("failed to run id -u")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn xml_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
