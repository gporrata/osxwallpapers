use anyhow::Result;
use std::process::Child;
use tokio::sync::mpsc;

#[derive(Debug, Clone, Copy)]
pub enum Event {
    Next,
    DeleteNext,
    Info,
    Quit,
}

impl Event {
    pub fn as_wire(self) -> &'static str {
        match self {
            Self::Next => "next",
            Self::DeleteNext => "delete-next",
            Self::Info => "info",
            Self::Quit => "quit",
        }
    }

    pub fn from_wire(value: &str) -> Option<Self> {
        match value.trim() {
            "next" => Some(Self::Next),
            "delete-next" => Some(Self::DeleteNext),
            "info" => Some(Self::Info),
            "quit" => Some(Self::Quit),
            _ => None,
        }
    }
}

pub fn spawn(_tx: mpsc::UnboundedSender<Event>) -> Option<Child> {
    match spawn_macos_status_item() {
        Ok(child) => Some(child),
        Err(e) => {
            if cfg!(target_os = "macos") {
                eprintln!("Menu bar error: {e}");
            }
            None
        }
    }
}

#[cfg(target_os = "macos")]
fn spawn_macos_status_item() -> Result<Child> {
    use anyhow::Context;
    use std::process::{Command, Stdio};

    let bin = std::env::current_exe()
        .context("could not determine binary path")?
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('"', "\\\"");

    let script = format!(
        r#"
use framework "Foundation"
use framework "AppKit"
use scripting additions

property statusItem : missing value
property binPath : "{bin}"

on run
    set statusItem to current application's NSStatusBar's systemStatusBar()'s statusItemWithLength:(current application's NSVariableStatusItemLength)
    statusItem's button()'s setTitle:"OSX"
    set appMenu to current application's NSMenu's alloc()'s init()
    my addItem(appMenu, "Next Wallpaper", "next:")
    my addItem(appMenu, "Delete + Next Wallpaper", "deleteNext:")
    appMenu's addItem:(current application's NSMenuItem's separatorItem())
    my addItem(appMenu, "Info", "info:")
    appMenu's addItem:(current application's NSMenuItem's separatorItem())
    my addItem(appMenu, "Quit", "quit:")
    statusItem's setMenu:appMenu
    current application's NSApplication's sharedApplication()'s run()
end run

on addItem(appMenu, titleText, actionName)
    set menuItem to current application's NSMenuItem's alloc()'s initWithTitle:titleText action:actionName keyEquivalent:""
    menuItem's setTarget:me
    appMenu's addItem:menuItem
end addItem

on next:sender
    do shell script quoted form of binPath & " control next"
end next:

on deleteNext:sender
    do shell script quoted form of binPath & " control delete-next"
end deleteNext:

on info:sender
    do shell script quoted form of binPath & " control info"
end info:

on quit:sender
    do shell script quoted form of binPath & " control quit"
    current application's NSStatusBar's systemStatusBar()'s removeStatusItem:statusItem
    current application's NSApplication's sharedApplication()'s terminate:me
end quit:
"#
    );

    Command::new("osascript")
        .arg("-e")
        .arg(script)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .context("failed to launch macOS menu bar app")
}

#[cfg(not(target_os = "macos"))]
fn spawn_macos_status_item() -> Result<Child> {
    anyhow::bail!("menu bar app is available only on macOS")
}
