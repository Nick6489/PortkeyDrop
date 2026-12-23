# PortkeyDrop

A keyboard-first file transfer client that works the way you do.

PortkeyDrop is a desktop client for SFTP, FTP, FTPS, and WebDAV. Connect to your servers, move files, and track every transfer without ever reaching for a mouse. Its dual-pane interface keeps local and remote files clear, labeled, and ready for screen readers including NVDA, JAWS, and VoiceOver.

## Layout

The top row shows local files on the left and remote files on the right. Each file list has its own editable path. Use Shift+Arrow or Ctrl+Arrow/Space to select multiple items for batch transfers.

The transfer queue sits below the local files. Progress updates keep your selected job in place. Press Space to hear its latest status, or Tab to the available queue actions. The activity log sits below the remote files. Escape from the queue list or log returns to the last file pane.

The status bar shows the combined upload and download speed over the last second. Press **Ctrl+4** or choose **Transfer > Report Transfer Speed** to hear the current rate without moving focus.

## Sound Packs

Portkey Drop includes a built-in default sound pack with short cues for transfers, connections, file operations, and general app events. Sound packs live under a pack folder with section subfolders, such as `default/transfers/transfer_complete.ogg`, and a `pack.json` manifest maps each event to its sound file.

## Keyboard Shortcuts

PortkeyDrop keeps its original keyboard shortcuts by default. In **File > Settings > Keyboard**, choose **PortkeyDrop** or **FlashFXP** and use **Customize shortcuts** to edit the selected profile. Save Settings to apply the changes. Each profile remembers its own changes. **Help > Keyboard Shortcuts** lists the active bindings.

The FlashFXP profile uses F4 for Site Manager, F5 for Refresh, F6 for Settings, F8 for Quick Connect, Ctrl+J to disconnect, and Alt+X to exit. Both profiles use **Ctrl+Tab** to switch directly between local and remote files, **Ctrl+4** to speak transfer speed, and Ctrl+T to transfer the selection. FlashFXP commands without a PortkeyDrop equivalent are not emulated.

In the **FlashFXP** profile, press **Ctrl+Q** to add selected items to the queue without starting them. Press **Ctrl+Z** to start queued items for this connection. Both commands are also on the Transfer menu. After disconnecting or restarting, reconnect to the original server and retry restored items individually. On macOS, the queue shortcuts use physical Control. **Command+Q** always quits.

The following table shows the PortkeyDrop defaults.

| Shortcut | Action |
|---|---|
| Ctrl+T | Transfer selected items: uploads from local pane, downloads from remote pane |
| Ctrl+U | Upload selected local items to remote |
| Ctrl+D | Download selected remote items to local |
| Ctrl+N | Quick Connect |
| Ctrl+S | Site Manager |
| Ctrl+R | Refresh active pane |
| Ctrl+F | Filter active pane |
| Ctrl+I | File properties |
| Ctrl+Shift+N | New directory |
| Ctrl+Tab | Switch directly between local and remote files |
| Ctrl+4 | Speak transfer speed |
| Ctrl+Q | Exit Portkey Drop |
| F6 | Cycle through local files, remote files, the queue and the visible activity log |
| Ctrl+1, Ctrl+2, Ctrl+3 | Focus local files, remote files or the activity log |
| Ctrl+Shift+T | Focus the transfer queue |
| Ctrl+Enter | Reconnect using the last connection details or open Quick Connect |
| Enter | Open directory / download file |
| Backspace, Alt+Left, Alt+Up, Ctrl+Up, Ctrl+[ | Parent directory |
| Delete | Delete selected |
| F2 | Rename selected |

## Protocols

Implemented:

- **SFTP** (default) — SSH-based, most secure
- **FTP** — Legacy support
- **FTP with SSL (AUTH SSL)** — Explicit SSL upgrade for FTP servers which require it
- **FTPS** — FTP over SSL/TLS
- **WebDAV** — Experimental HTTP-based support for compatible servers and cloud services

Planned:

- **SCP** — Fast SSH transfers (planned)

## Security

Saved connection passwords are stored in your system's secure keyring (Windows Credential Locker, macOS Keychain, Linux Secret Service) and never written to disk in plaintext.

## Install

Packaged builds for Windows (installer and portable ZIP) and macOS are published on the [releases page](https://github.com/Nick6489/PortkeyDrop/releases). Linux downloads are currently paused while packaging compatibility is repaired; older releases may still have Linux assets.

To run from source you need a Rust toolchain (1.89 or newer) and a C++ compiler, since wxWidgets is built from source on first compile.

```bash
git clone https://github.com/Nick6489/PortkeyDrop.git
cd PortkeyDrop
cargo run --release
```

## Development

Start changes from `dev` and open pull requests against `dev`. See the
[maintainer guide](docs/maintaining.md) for checks, nightly builds, and release promotion.

```bash
cargo test            # Run the test suite
cargo build           # Debug build
cargo clippy          # Lints
cargo fmt             # Format
```

The workspace is two crates:

| Crate | Contents |
|---|---|
| `portkeydrop` | The wxWidgets front end: window, panes, dialogs |
| `portkeydrop-core` | Protocols, transfers, settings, sites, sound packs, updates |

Speech uses the `prismer` crate, which builds the Prism library.

`portkeydrop-core` has no UI dependency, so protocol parsing, transfer rules, and
credential handling are all tested without a display.

## Build

```bash
cargo build --release
```

On Windows the executable embeds an application manifest requesting Common
Controls 6. That is not optional: wxWidgets imports `GetWindowSubclass`, which
only version 6 exports, so a build without the manifest will not start.

## License

MIT
