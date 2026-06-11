# Prompt

Implement the full `osxwallpapers` app in this repository according to this plan. Use the sibling `../gtkwallpapers` Rust app as the reference for CLI behavior, provider support, daemon behavior, and menu actions. Port the app to macOS while preserving the same overall command set and user experience. Store config and downloaded wallpapers under `~/.config/osxwallpapers`. Support Unsplash, Pexels, Pixabay, and Wallhaven exactly. Use a LaunchAgent for the background daemon. Set wallpapers across all macOS displays and spaces, allowing each desktop space to receive a different random wallpaper. Implement a macOS menu bar app with Next Wallpaper, Delete + Next Wallpaper, Info, and Quit. `Delete + Next Wallpaper` should delete the wallpaper currently assigned to the active desktop space, falling back to the daemon's last assigned wallpaper only if macOS does not expose the active desktop wallpaper reliably. Keep implementation commits scoped as described below, verify each step, and update the README if behavior changes.

# Commit Plan

## Commit 1: Scaffold Rust Project

Create the initial Rust binary crate for `osxwallpapers`.

Implementation:

- Add `Cargo.toml` with package name `osxwallpapers`.
- Add `src/main.rs` with the CLI command structure.
- Mirror the sibling app command set:
  - `start`
  - `stop`
  - `restart`
  - `status`
  - `uninstall`
  - `terms`
  - `key`
  - `update`
  - `init`
  - `next`
  - hidden `daemon`
  - `path`
- Add dependencies needed for CLI parsing, async runtime, HTTP, JSON config, dialogs, duration parsing, and image metadata.
- Add a basic module layout:
  - `config.rs`
  - `providers.rs`
  - `terms.rs`
  - `wallpaper.rs`
  - `daemon.rs`
  - `service.rs`
  - `menubar.rs`

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Verify `osxwallpapers --help` shows the expected commands.

## Commit 2: Port Config and Term Management

Implement configuration storage and search term management.

Implementation:

- Store config at `~/.config/osxwallpapers/config.json`.
- Store wallpapers in per-provider directories under `~/.config/osxwallpapers`.
- Port the config shape from `gtkwallpapers`, renaming only user-facing app names.
- Support the same provider API key fields:
  - `unsplash_api_key`
  - `pexels_api_key`
  - `pixabay_api_key`
  - `wallhaven_api_key`
- Default rotation interval to 30 minutes.
- Implement `terms <term> [terms...]`.
- Implement interactive `terms` with keyboard navigation and delete behavior.
- Implement `key <provider> <key>`, `key <provider>`, and `key`.
- Implement `update <frequency>`.
- Implement `path`.

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Add, list, and remove terms locally.
- Set and clear each provider key.
- Confirm files are written under `~/.config/osxwallpapers`.

## Commit 3: Port Photo Providers

Port wallpaper download support from the sibling app.

Implementation:

- Port Unsplash search/download behavior.
- Port Pexels search/download behavior.
- Port Pixabay search/download behavior.
- Port Wallhaven search/download behavior.
- Keep Wallhaven usable without a key for SFW content.
- Download one random image per search term per configured provider.
- Preserve per-provider storage directories.
- Avoid re-downloading files that already exist.
- Implement `init`.

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- With configured keys, run `osxwallpapers init`.
- Verify downloaded images are saved in the expected provider folders.
- Verify missing provider keys skip only the providers that require keys.

## Commit 4: Implement macOS Wallpaper Control

Implement macOS-specific wallpaper selection, setting, deletion, and info.

Implementation:

- Implement wallpaper pool scanning across provider directories.
- Pick random images from all provider folders.
- Implement `next`.
- Use AppleScript through `osascript` to set wallpapers on all macOS displays and spaces.
- Assign wallpapers per desktop/space so different spaces can receive different images.
- Track the wallpaper assigned to the active/current desktop space when possible.
- Implement active desktop wallpaper lookup.
- Implement `Delete + Next Wallpaper` support by deleting the active desktop/space wallpaper.
- If active desktop lookup is unreliable, fall back to deleting the daemon's last assigned wallpaper.
- Implement `Info` using macOS dialog support, likely `osascript display dialog`, and include:
  - base file name
  - image dimensions
  - provider
  - downloaded timestamp

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Run `osxwallpapers next` on macOS.
- Confirm all displays/spaces receive wallpapers.
- Confirm multiple spaces can receive different wallpapers.
- Confirm `Info` displays metadata.
- Confirm delete behavior removes the active desktop/space wallpaper when possible.

## Commit 5: Implement LaunchAgent Service

Implement macOS background service management.

Implementation:

- Add LaunchAgent plist generation at `~/Library/LaunchAgents/com.gporrata.osxwallpapers.plist`.
- Use the current executable path in the plist.
- Run the hidden `daemon` command from the LaunchAgent.
- Implement:
  - `start`
  - `stop`
  - `restart`
  - `status`
  - `uninstall`
- Use `launchctl bootstrap`, `bootout`, `kickstart`, and related commands as appropriate.
- Ensure stdout/stderr logs are written to a predictable location under `~/.config/osxwallpapers`.

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Run `osxwallpapers start`.
- Confirm the LaunchAgent exists and is loaded.
- Run `osxwallpapers status`.
- Confirm daemon logs are written.
- Run `osxwallpapers stop`.
- Run `osxwallpapers uninstall`.

## Commit 6: Implement Daemon Loop

Implement the rotating wallpaper daemon.

Implementation:

- Load config each rotation cycle.
- If the wallpaper pool is empty and terms are configured, download wallpapers.
- Rotate wallpapers on the configured interval.
- After a successful rotation, refresh/download wallpapers in the background.
- Accept events from the menu bar app:
  - next
  - delete active and next
  - info
  - quit
- Keep behavior consistent with the sibling GTK app.

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Start the daemon.
- Confirm scheduled rotation happens.
- Confirm changing `update <frequency>` affects the next cycle without restarting.
- Confirm empty pool bootstraps via provider downloads when terms exist.

## Commit 7: Implement Menu Bar App

Implement the macOS menu bar UI.

Implementation:

- Add native macOS menu bar support.
- Provide menu actions:
  - Next Wallpaper
  - Delete + Next Wallpaper
  - Info
  - Quit
- Make the primary click action rotate to the next wallpaper when feasible.
- Wire menu actions into the same daemon/control logic.
- Add a small bundled menu bar icon asset.
- Ensure menu bar quit exits only the menu bar process if the daemon is managed separately, or exits the combined process if the daemon and menu bar run together.

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Launch the app on macOS.
- Confirm the menu bar icon appears.
- Confirm each menu action works.
- Confirm Delete + Next deletes the active desktop/space wallpaper when possible.

## Commit 8: Documentation and Packaging Polish

Finish docs and install behavior.

Implementation:

- Update `README.md` with any final command names or caveats discovered during implementation.
- Document macOS permissions if needed for AppleScript, Desktop control, Automation, or Accessibility.
- Document where logs are written.
- Document how to install and uninstall.
- Add `.gitignore`.
- Consider adding a simple install script only if it meaningfully improves setup.

Verification:

- Run `cargo fmt`.
- Run `cargo check`.
- Run the documented getting-started flow from a clean config.
- Confirm all README commands are accurate.

# Notes

- Keep user-facing behavior close to `gtkwallpapers`.
- Keep the platform-specific code isolated so provider/config logic remains portable.
- Prefer small, reviewable commits.
- Avoid changing unrelated behavior from the sibling app unless macOS requires it.
- If macOS cannot reliably expose the active desktop/space wallpaper, document the fallback clearly.
