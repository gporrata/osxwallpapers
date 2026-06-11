# osxwallpapers

Rotating wallpaper CLI, LaunchAgent daemon, and macOS menu bar controller inspired by `gtkwallpapers`.

`osxwallpapers` downloads wallpapers from Unsplash, Pexels, Pixabay, and Wallhaven using your configured search terms, stores them under `~/.config/osxwallpapers`, and rotates wallpapers across macOS desktops. When macOS exposes multiple desktops to AppleScript, each one can receive a different random wallpaper.

## Installation

```sh
cargo install --path .
```

macOS may ask for Automation permission the first time `osxwallpapers` controls System Events through AppleScript. Allow it so the daemon can set desktop pictures and show Info dialogs.

## Getting Started

Add API keys for the providers you want to use:

```sh
osxwallpapers key unsplash <key>
osxwallpapers key pexels <key>
osxwallpapers key pixabay <key>
```

Wallhaven works for SFW wallpapers without a key. You can still set one with:

```sh
osxwallpapers key wallhaven <key>
```

Add search terms, download an initial pool, then start the LaunchAgent:

```sh
osxwallpapers terms mountains "sunset sky" ocean
osxwallpapers init
osxwallpapers start
```

## Commands

| Command | Description |
|---|---|
| `osxwallpapers start` | Install and start `~/Library/LaunchAgents/com.gporrata.osxwallpapers.plist` |
| `osxwallpapers stop` | Stop the LaunchAgent |
| `osxwallpapers restart` | Restart the LaunchAgent |
| `osxwallpapers status` | Show LaunchAgent status and log paths |
| `osxwallpapers uninstall` | Stop and remove the LaunchAgent |
| `osxwallpapers terms <term> [terms...]` | Add one or more search terms |
| `osxwallpapers terms` | Open interactive term deletion with keyboard navigation |
| `osxwallpapers key` | Show configured provider key status |
| `osxwallpapers key <provider> <key>` | Set a provider API key |
| `osxwallpapers key <provider>` | Clear a provider API key |
| `osxwallpapers init` | Download one random image per term from each configured provider |
| `osxwallpapers next` | Switch wallpapers immediately |
| `osxwallpapers update <frequency>` | Set rotation interval, such as `30m`, `1h`, or `2h30m` |
| `osxwallpapers path` | Print provider wallpaper folders |

## Menu Bar App

The daemon starts a small macOS status item with these actions:

- Next Wallpaper
- Delete + Next Wallpaper
- Info
- Quit

`Delete + Next Wallpaper` first asks macOS for the active desktop wallpaper and deletes it if it belongs to `~/.config/osxwallpapers`. If macOS does not expose that value reliably, it falls back to the daemon's last assigned wallpaper.

## Files

```text
~/.config/osxwallpapers/
  config.json
  state.json
  daemon.sock
  daemon.out.log
  daemon.err.log
  unsplash/
  pexels/
  pixabay/
  wallhaven/
```

Downloaded wallpapers are stored in per-provider folders. LaunchAgent logs are written to `daemon.out.log` and `daemon.err.log`.
