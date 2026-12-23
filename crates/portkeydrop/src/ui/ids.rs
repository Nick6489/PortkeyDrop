//! Menu and command identifiers, and the keyboard shortcuts bound to them.
//!
//! Keeping the accelerator alongside the label means the Keyboard Shortcuts
//! window is generated from the same table the menus are built from, so the two
//! cannot drift apart.

use wxdragon::id::Id;

/// Base for this app's ids, above wxWidgets' own reserved range.
const BASE: Id = 6000;

pub const ID_CONNECT: Id = BASE + 1;
pub const ID_DISCONNECT: Id = BASE + 2;
pub const ID_SITE_MANAGER: Id = BASE + 3;
pub const ID_QUICK_CONNECT: Id = BASE + 4;
pub const ID_SAVE_CONNECTION: Id = BASE + 5;
pub const ID_IMPORT_CONNECTIONS: Id = BASE + 6;

pub const ID_TRANSFER: Id = BASE + 10;
pub const ID_UPLOAD: Id = BASE + 11;
pub const ID_DOWNLOAD: Id = BASE + 12;
pub const ID_QUEUE_SELECTED: Id = BASE + 16;
pub const ID_START_QUEUE: Id = BASE + 17;
pub const ID_REPORT_SPEED: Id = BASE + 15;
pub const ID_TRANSFER_QUEUE: Id = BASE + 13;
pub const ID_RETRY_LAST_FAILED: Id = BASE + 14;

pub const ID_REFRESH: Id = BASE + 20;
pub const ID_HOME_DIR: Id = BASE + 21;
pub const ID_PARENT_DIR: Id = BASE + 22;
pub const ID_SHOW_HIDDEN: Id = BASE + 23;
pub const ID_FILTER: Id = BASE + 24;
pub const ID_SORT_NAME: Id = BASE + 25;
pub const ID_SORT_SIZE: Id = BASE + 26;
pub const ID_SORT_TYPE: Id = BASE + 27;
pub const ID_SORT_MODIFIED: Id = BASE + 28;
pub const ID_TOGGLE_ACTIVITY_LOG: Id = BASE + 29;

pub const ID_DELETE: Id = BASE + 40;
pub const ID_RENAME: Id = BASE + 41;
pub const ID_MKDIR: Id = BASE + 42;
pub const ID_PROPERTIES: Id = BASE + 43;
pub const ID_PASTE: Id = BASE + 44;

pub const ID_SETTINGS: Id = BASE + 50;
pub const ID_SOUNDPACKS: Id = BASE + 51;
pub const ID_CHECK_UPDATES: Id = BASE + 52;
pub const ID_KEYBOARD_SHORTCUTS: Id = BASE + 53;

pub const ID_SWITCH_PANE_FOCUS: Id = BASE + 60;
pub const ID_FOCUS_LOCAL_PANE: Id = BASE + 61;
pub const ID_FOCUS_REMOTE_PANE: Id = BASE + 62;
pub const ID_FOCUS_ACTIVITY_LOG: Id = BASE + 63;
pub const ID_FOCUS_ADDRESS_BAR: Id = BASE + 64;
pub const ID_CONNECT_FROM_BAR: Id = BASE + 65;

pub const ID_TRAY_SHOW: Id = BASE + 70;
pub const ID_TRAY_QUEUE: Id = BASE + 71;
pub const ID_TRAY_UPDATES: Id = BASE + 72;

pub const ID_OTHER_PANE: Id = BASE + 73;

use portkeydrop_core::shortcuts::{Action, Keyboard, SHORTCUTS};

pub fn menu_id(action: Action) -> Option<Id> {
    Some(match action {
        Action::QuickConnect => ID_QUICK_CONNECT,
        Action::ConnectFromBar => ID_CONNECT_FROM_BAR,
        Action::SiteManager => ID_SITE_MANAGER,
        Action::Disconnect => ID_DISCONNECT,
        Action::SwitchPaneFocus => ID_SWITCH_PANE_FOCUS,
        Action::OtherPane => ID_OTHER_PANE,
        Action::FocusLocalPane => ID_FOCUS_LOCAL_PANE,
        Action::FocusRemotePane => ID_FOCUS_REMOTE_PANE,
        Action::FocusActivityLog => ID_FOCUS_ACTIVITY_LOG,
        Action::FocusAddressBar => ID_FOCUS_ADDRESS_BAR,
        Action::HomeDir => ID_HOME_DIR,
        Action::Transfer => ID_TRANSFER,
        Action::Upload => ID_UPLOAD,
        Action::Download => ID_DOWNLOAD,
        Action::Paste => ID_PASTE,
        Action::QueueSelected => ID_QUEUE_SELECTED,
        Action::StartQueue => ID_START_QUEUE,
        Action::ReportSpeed => ID_REPORT_SPEED,
        Action::TransferQueue => ID_TRANSFER_QUEUE,
        Action::Mkdir => ID_MKDIR,
        Action::Properties => ID_PROPERTIES,
        Action::Refresh => ID_REFRESH,
        Action::Filter => ID_FILTER,
        Action::Settings => ID_SETTINGS,
        Action::Exit => wxdragon::prelude::ID_EXIT,
        _ => return None,
    })
}

pub fn labelled(map: &Keyboard, label: &str, command: Id) -> String {
    let keys = SHORTCUTS
        .iter()
        .find(|s| menu_id(s.action) == Some(command))
        .map(|s| map.accelerator(s.action))
        .unwrap_or_default();
    wx_utils::menu_label(label, &keys)
}

pub fn shortcuts_text(map: &Keyboard) -> String {
    let mut out = format!("{} keyboard shortcuts\n", map.profile.name());
    let mut section = "";
    for item in SHORTCUTS {
        let keys = map.keys(item.action);
        if keys.is_empty() {
            continue;
        }
        if item.section != section {
            section = item.section;
            out.push_str(&format!("\n{section}\n"));
        }
        let display = if cfg!(target_os = "macos") {
            map.chord(item.action)
                .map(|key| key.to_display_string())
                .unwrap_or_else(|| keys.to_owned())
        } else {
            keys.to_owned()
        };
        out.push_str(&format!("  {display:<16}{}\n", item.description));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_command_id_is_distinct() {
        // A duplicate would silently route one menu item to another's handler.
        let ids = [
            ID_OTHER_PANE,
            ID_CONNECT,
            ID_DISCONNECT,
            ID_SITE_MANAGER,
            ID_QUICK_CONNECT,
            ID_SAVE_CONNECTION,
            ID_IMPORT_CONNECTIONS,
            ID_TRANSFER,
            ID_UPLOAD,
            ID_DOWNLOAD,
            ID_QUEUE_SELECTED,
            ID_START_QUEUE,
            ID_REPORT_SPEED,
            ID_TRANSFER_QUEUE,
            ID_RETRY_LAST_FAILED,
            ID_REFRESH,
            ID_HOME_DIR,
            ID_PARENT_DIR,
            ID_SHOW_HIDDEN,
            ID_FILTER,
            ID_SORT_NAME,
            ID_SORT_SIZE,
            ID_SORT_TYPE,
            ID_SORT_MODIFIED,
            ID_TOGGLE_ACTIVITY_LOG,
            ID_DELETE,
            ID_RENAME,
            ID_MKDIR,
            ID_PROPERTIES,
            ID_PASTE,
            ID_SETTINGS,
            ID_SOUNDPACKS,
            ID_CHECK_UPDATES,
            ID_KEYBOARD_SHORTCUTS,
            ID_SWITCH_PANE_FOCUS,
            ID_FOCUS_LOCAL_PANE,
            ID_FOCUS_REMOTE_PANE,
            ID_FOCUS_ACTIVITY_LOG,
            ID_FOCUS_ADDRESS_BAR,
            ID_CONNECT_FROM_BAR,
            ID_TRAY_SHOW,
            ID_TRAY_QUEUE,
            ID_TRAY_UPDATES,
        ];
        let unique: HashSet<i32> = ids.iter().copied().collect();
        assert_eq!(unique.len(), ids.len(), "duplicate command id");
    }

    #[test]
    fn command_ids_sit_above_the_reserved_range() {
        // wxWidgets reserves the low ids for its own stock items.
        const { assert!(ID_CONNECT > wxdragon::id::ID_HIGHEST) };
    }

    #[test]
    fn the_shortcut_reference_covers_every_documented_group() {
        let text = shortcuts_text(&Keyboard::default());
        for section in ["Connection", "Navigation", "Transfers", "File operations"] {
            assert!(text.contains(section), "missing section {section}");
        }
    }

    #[test]
    fn the_shortcut_reference_lists_the_transfer_keys() {
        let text = shortcuts_text(&Keyboard::default());
        let expected = if cfg!(target_os = "macos") {
            ["Cmd+T", "Cmd+U", "Cmd+D", "Shift+Cmd+T"]
        } else {
            ["Ctrl+T", "Ctrl+U", "Ctrl+D", "Ctrl+Shift+T"]
        };
        for key in expected {
            assert!(text.contains(key), "{key}");
        }
    }

    #[test]
    fn every_frame_command_has_one_menu_id_and_controls_have_none() {
        use portkeydrop_core::shortcuts::Scope;
        let mut seen = HashSet::new();
        for shortcut in SHORTCUTS {
            let id = menu_id(shortcut.action);
            assert_eq!(id.is_some(), shortcut.scope == Scope::Menu);
            if let Some(id) = id {
                assert!(seen.insert(id));
            }
        }
    }

    #[test]
    fn speed_and_pane_switch_are_in_both_profiles() {
        for profile in [
            portkeydrop_core::shortcuts::Profile::PortkeyDrop,
            portkeydrop_core::shortcuts::Profile::FlashFxp,
        ] {
            let mut map = Keyboard::default();
            map.profile = profile;
            assert_eq!(labelled(&map, "Speed", ID_REPORT_SPEED), "Speed\tCtrl+4");
            assert_eq!(labelled(&map, "Switch", ID_OTHER_PANE), "Switch\tCtrl+Tab");
            let help = shortcuts_text(&map);
            let modifier = if cfg!(target_os = "macos") {
                "Cmd"
            } else {
                "Ctrl"
            };
            assert!(
                help.contains(&format!("{modifier}+4"))
                    && help.contains(&format!("{modifier}+Tab"))
            );
        }
    }

    #[test]
    fn queue_and_exit_are_distinct_in_flashfxp() {
        let mut map = Keyboard::default();
        assert_eq!(labelled(&map, "Queue", ID_QUEUE_SELECTED), "Queue");
        map.profile = portkeydrop_core::shortcuts::Profile::FlashFxp;
        let modifier = if cfg!(target_os = "macos") {
            "RawCtrl"
        } else {
            "Ctrl"
        };
        assert_eq!(
            labelled(&map, "Queue", ID_QUEUE_SELECTED),
            format!("Queue\t{modifier}+Q")
        );
        assert_eq!(
            labelled(&map, "Start", ID_START_QUEUE),
            format!("Start\t{modifier}+Z")
        );
        assert_eq!(
            labelled(&map, "Exit", wxdragon::prelude::ID_EXIT),
            "Exit\tAlt+X"
        );
    }

    #[test]
    fn menus_and_help_use_the_active_profile() {
        use portkeydrop_core::shortcuts::Profile;
        let mut map = Keyboard::default();
        assert_eq!(labelled(&map, "&Refresh", ID_REFRESH), "&Refresh\tCtrl+R");
        assert_eq!(labelled(&map, "&Disconnect", ID_DISCONNECT), "&Disconnect");
        map.profile = Profile::FlashFxp;
        assert_eq!(labelled(&map, "&Refresh", ID_REFRESH), "&Refresh\tF5");
        assert!(shortcuts_text(&map).contains("F5"));
        map.set(Action::Refresh, None);
        assert_eq!(labelled(&map, "&Refresh", ID_REFRESH), "&Refresh");
        assert!(!shortcuts_text(&map).contains("Refresh the active pane"));
    }
}
