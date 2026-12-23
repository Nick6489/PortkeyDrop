//! Persistent keyboard profiles. Only differences from each preset go on disk.
pub use key_chord::KeyChord;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Profile {
    #[serde(rename = "flashfxp")]
    FlashFxp,
    #[default]
    #[serde(rename = "portkeydrop", other)]
    PortkeyDrop,
}

impl Profile {
    pub fn name(self) -> &'static str {
        match self {
            Self::PortkeyDrop => "PortkeyDrop",
            Self::FlashFxp => "FlashFXP",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Menu,
    List,
    Fixed,
}

/// Each alternate has a stable identifier, independent of menu IDs and labels.
macro_rules! shortcuts {
    ($($id:ident, $scope:ident, $section:literal, $description:literal, $pkd:literal, $flash:literal;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Action { $($id,)+ }
        impl Action {
            pub fn id(self) -> &'static str { match self { $(Self::$id => stringify!($id),)+ } }
            pub fn spec(self) -> &'static Shortcut { &SHORTCUTS[self as usize] }
        }
        pub const SHORTCUTS: &[Shortcut] = &[$(Shortcut {
            action: Action::$id, section: $section, description: $description,
            scope: Scope::$scope, portkey: $pkd, flash: $flash,
        },)+];
    };
}

pub struct Shortcut {
    pub action: Action,
    pub scope: Scope,
    pub section: &'static str,
    pub description: &'static str,
    portkey: &'static str,
    flash: &'static str,
}

shortcuts! {
    QuickConnect, Menu, "Connection", "Open Quick Connect", "Ctrl+N", "F8";
    ConnectHere, Fixed, "Connection", "Connect, from any quick connect field", "Enter", "Enter";
    ConnectFromBar, Menu, "Connection", "Connect using Quick Connect", "Ctrl+Enter", "Ctrl+Enter";
    DismissBar, Fixed, "Connection", "Dismiss Quick Connect", "Escape", "Escape";
    SiteManager, Menu, "Connection", "Site Manager", "Ctrl+S", "F4";
    Disconnect, Menu, "Connection", "Disconnect", "", "Ctrl+J";
    SwitchPaneFocus, Menu, "Navigation", "Cycle between panes: local, remote, queue, activity log", "F6", "";
    OtherPane, Menu, "Navigation", "Switch between local and remote files", "Ctrl+Tab", "Ctrl+Tab";
    FocusLocalPane, Menu, "Navigation", "Focus local files", "Ctrl+1", "Ctrl+1";
    FocusRemotePane, Menu, "Navigation", "Focus remote files", "Ctrl+2", "Ctrl+2";
    FocusActivityLog, Menu, "Navigation", "Focus the activity log", "Ctrl+3", "Ctrl+3";
    FocusAddressBar, Menu, "Navigation", "Focus the path bar, or Quick Connect", "Ctrl+L", "Ctrl+Insert";
    OpenFolder, Fixed, "Navigation", "Open the selected directory", "Enter", "Enter";
    Parent, List, "Navigation", "Go to the parent directory", "Backspace", "Backspace";
    ParentLeft, List, "Navigation", "Go to the parent directory (alternate 1)", "Alt+Left", "Alt+Left";
    ParentUp, List, "Navigation", "Go to the parent directory (alternate 2)", "Alt+Up", "Alt+Up";
    ParentCmdUp, List, "Navigation", "Go to the parent directory (alternate 3)", "Ctrl+Up", "Ctrl+Up";
    ParentBracket, List, "Navigation", "Go to the parent directory (alternate 4)", "Ctrl+[", "Ctrl+[";
    ParentFlash, List, "Navigation", "Go to the parent directory (alternate 5)", "", "Ctrl+H";
    HomeDir, Menu, "Navigation", "Go to the home directory", "Ctrl+H", "";
    Transfer, Menu, "Transfers", "Transfer the selection: upload from local, download from remote", "Ctrl+T", "Ctrl+T";
    Upload, Menu, "Transfers", "Upload the selected local items", "Ctrl+U", "";
    Download, Menu, "Transfers", "Download the selected remote items", "Ctrl+D", "";
    Paste, Menu, "Transfers", "Paste files from the clipboard into the focused pane", "Ctrl+V", "";
    ReportSpeed, Menu, "Transfers", "Speak transfer speed", "Ctrl+4", "Ctrl+4";
    QueueSelected, Menu, "Transfers", "Add selected items to the queue", "", "Ctrl+Q";
    StartQueue, Menu, "Transfers", "Start queued transfers", "", "Ctrl+Z";
    TransferQueue, Menu, "Transfers", "Focus the transfer queue", "Ctrl+Shift+T", "Ctrl+Shift+T";
    Delete, List, "File operations", "Delete the selection", "Delete", "Delete";
    Rename, List, "File operations", "Rename the selection", "F2", "F2";
    RenameFlash, List, "File operations", "Rename the selection (alternate)", "", "Ctrl+N";
    Mkdir, Menu, "File operations", "New directory", "Ctrl+Shift+N", "Insert";
    Properties, Menu, "File operations", "File properties", "Ctrl+I", "";
    Refresh, Menu, "File operations", "Refresh the active pane", "Ctrl+R", "F5";
    Filter, Menu, "File operations", "Filter the file list", "Ctrl+F", "Ctrl+F";
    ContextMenu, Fixed, "File operations", "Context menu", "Shift+F10", "Shift+F10";
    Settings, Menu, "Application", "Settings", "", "F6";
    Exit, Menu, "Application", "Exit Portkey Drop", "Ctrl+Q", "Alt+X";
}

type Overrides = BTreeMap<String, String>;

#[derive(Clone, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keyboard {
    pub profile: Profile,
    #[serde(skip_serializing_if = "Overrides::is_empty")]
    portkeydrop: Overrides,
    #[serde(skip_serializing_if = "Overrides::is_empty")]
    flashfxp: Overrides,
}

impl Keyboard {
    fn overrides_mut(&mut self) -> &mut Overrides {
        match self.profile {
            Profile::PortkeyDrop => &mut self.portkeydrop,
            Profile::FlashFxp => &mut self.flashfxp,
        }
    }

    fn preset(&self, action: Action) -> &'static str {
        match self.profile {
            Profile::PortkeyDrop => action.spec().portkey,
            Profile::FlashFxp => action.spec().flash,
        }
    }

    pub fn keys(&self, action: Action) -> &str {
        let overrides = match self.profile {
            Profile::PortkeyDrop => &self.portkeydrop,
            Profile::FlashFxp => &self.flashfxp,
        };
        if action.spec().scope != Scope::Fixed {
            if let Some(value) = overrides.get(action.id()) {
                return value;
            }
        }
        self.preset(action)
    }

    /// wxWidgets maps Ctrl to Command on macOS. The FlashFXP queue
    /// commands use physical Control so Command+Q and Command+Z stay free.
    fn platform_chord(&self, action: Action, macos: bool) -> Option<KeyChord> {
        let mut chord = KeyChord::parse(self.keys(action))?;
        if macos && matches!(action, Action::QueueSelected | Action::StartQueue) && chord.ctrl {
            chord.ctrl = false;
            chord.raw_ctrl = true;
        }
        Some(chord)
    }

    pub fn accelerator(&self, action: Action) -> String {
        self.chord(action)
            .map(|key| key.to_shortcut_string())
            .unwrap_or_default()
    }

    pub fn chord(&self, action: Action) -> Option<KeyChord> {
        self.platform_chord(action, cfg!(target_os = "macos"))
    }

    fn conflicts(first: &KeyChord, second: &KeyChord) -> bool {
        (!cfg!(target_os = "macos") || first.raw_ctrl == second.raw_ctrl)
            && first.conflicts_with(second)
    }

    /// Editing takes place on a copy. Validate before applying the entire draft,
    /// so two keys can be swapped without persisting an intermediate conflict.
    pub fn set(&mut self, action: Action, chord: Option<KeyChord>) {
        if action.spec().scope == Scope::Fixed {
            return;
        }
        let value = chord
            .map(|mut key| {
                if matches!(action, Action::QueueSelected | Action::StartQueue) && key.raw_ctrl {
                    key.ctrl = true;
                    key.raw_ctrl = false;
                }
                key.to_shortcut_string()
            })
            .unwrap_or_default();
        if value == self.preset(action) {
            self.reset(action);
        } else {
            self.overrides_mut().insert(action.id().into(), value);
        }
    }

    pub fn reset(&mut self, action: Action) {
        self.overrides_mut().remove(action.id());
    }

    pub fn reset_all(&mut self) {
        self.overrides_mut().clear();
    }

    pub fn validate(&self) -> Result<(), String> {
        let mut seen: Vec<(KeyChord, &str)> = Vec::new();
        for item in SHORTCUTS {
            if item.scope == Scope::Fixed || self.keys(item.action).is_empty() {
                continue;
            }
            let keys = self.keys(item.action);
            let invalid = || {
                format!(
                    "Choose a different shortcut for {}. {keys} is reserved or unsupported.",
                    item.description
                )
            };
            let chord = KeyChord::parse(keys).ok_or_else(invalid)?;
            let key = chord.key.as_str();
            let function = key
                .strip_prefix('F')
                .and_then(|n| n.parse::<u8>().ok())
                .is_some_and(|n| (1..=24).contains(&n) && key == format!("F{n}"));
            let named = matches!(
                key,
                "Enter"
                    | "Tab"
                    | "Space"
                    | "Backspace"
                    | "Delete"
                    | "Insert"
                    | "Home"
                    | "End"
                    | "PageUp"
                    | "PageDown"
                    | "Left"
                    | "Right"
                    | "Up"
                    | "Down"
            );
            let printable = key.len() == 1 && key.as_bytes()[0].is_ascii_graphic();
            if cfg!(target_os = "macos")
                && chord.ctrl
                && !chord.shift
                && !chord.alt
                && key == "Q"
                && !matches!(
                    item.action,
                    Action::Exit | Action::QueueSelected | Action::StartQueue
                )
            {
                return Err(invalid());
            }
            if chord.win
                || chord.raw_ctrl
                || (!function && !named && !printable)
                || (!chord.alt
                    && !chord.ctrl
                    && !function
                    && !(item.scope == Scope::List
                        && matches!(key, "Backspace" | "Delete" | "Insert"))
                    && !(item.action == Action::Mkdir && key == "Insert"))
                || (key == "Tab" && (!chord.ctrl || chord.alt))
                || (key == "F10" && chord.shift && !chord.ctrl && !chord.alt)
                || (key == "F4" && chord.alt && !chord.ctrl)
            {
                return Err(invalid());
            }
            let chord = self.chord(item.action).ok_or_else(invalid)?;
            if let Some((_, other)) = seen.iter().find(|(k, _)| Self::conflicts(k, &chord)) {
                return Err(format!(
                    "{keys} is assigned to both {other} and {}. Clear one assignment first.",
                    item.description
                ));
            }
            seen.push((chord, item.description));
        }
        Ok(())
    }

    /// Reject malformed profiles independently, never discard unrelated settings.
    pub fn deserialize<'de, D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        let value = serde_json::Value::deserialize(de)?;
        let mut map: Self = serde_json::from_value(value).unwrap_or_default();
        let active = map.profile;
        for profile in [Profile::PortkeyDrop, Profile::FlashFxp] {
            map.profile = profile;
            // A saved Windows binding must not steal Quit on macOS.
            if cfg!(target_os = "macos") {
                for item in SHORTCUTS {
                    if item.action != Action::Exit
                        && map
                            .chord(item.action)
                            .is_some_and(|k| k.ctrl && !k.alt && !k.shift && k.key == "Q")
                    {
                        map.reset(item.action);
                    }
                }
            }
            // These commands previously had no default in one or both
            // profiles. A saved assignment takes priority over a new default.
            for action in [
                Action::OtherPane,
                Action::ReportSpeed,
                Action::QueueSelected,
                Action::StartQueue,
            ] {
                if map.overrides_mut().contains_key(action.id()) {
                    continue;
                }
                let Some(default) = map.chord(action) else {
                    continue;
                };
                let claimed = SHORTCUTS.iter().any(|item| {
                    item.scope != Scope::Fixed
                        && item.action != action
                        && map
                            .chord(item.action)
                            .is_some_and(|key| Self::conflicts(&key, &default))
                });
                if claimed {
                    map.set(action, None);
                }
            }
            if let Err(message) = map.validate() {
                log::warn!("Using {} defaults: {message}", profile.name());
                map.reset_all();
            }
        }
        map.profile = active;
        Ok(map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;

    #[test]
    fn presets_have_valid_unique_bindings_and_stable_ids() {
        let mut ids = std::collections::HashSet::new();
        for entry in SHORTCUTS {
            assert!(ids.insert(entry.action.id()));
            assert!(!entry.description.is_empty() && !entry.section.is_empty());
            assert_eq!(entry.action.spec().action, entry.action);
        }
        let mut map = Keyboard::default();
        map.validate().unwrap();
        assert_eq!(map.keys(Action::Exit), "Ctrl+Q");
        map.profile = Profile::FlashFxp;
        map.validate().unwrap();
        for (action, key) in [
            (Action::QuickConnect, "F8"),
            (Action::SiteManager, "F4"),
            (Action::Settings, "F6"),
            (Action::Exit, "Alt+X"),
            (Action::QueueSelected, "Ctrl+Q"),
            (Action::StartQueue, "Ctrl+Z"),
            (Action::Transfer, "Ctrl+T"),
        ] {
            assert_eq!(map.keys(action), key);
        }
    }

    #[test]
    fn flash_queue_uses_physical_control_on_mac() {
        let mut map = Keyboard::default();
        assert_eq!(
            map.platform_chord(Action::Exit, true)
                .unwrap()
                .to_shortcut_string(),
            "Ctrl+Q"
        );
        map.profile = Profile::FlashFxp;
        for (action, key) in [(Action::QueueSelected, "Q"), (Action::StartQueue, "Z")] {
            let mac = map.platform_chord(action, true).unwrap();
            assert_eq!(mac.to_shortcut_string(), format!("RawCtrl+{key}"));
            assert!(!mac.ctrl && mac.raw_ctrl);
            assert_eq!(
                map.platform_chord(action, false)
                    .unwrap()
                    .to_shortcut_string(),
                format!("Ctrl+{key}")
            );
        }
    }

    #[test]
    fn new_defaults_preserve_existing_user_shortcuts() {
        let settings=Settings::from_json(r#"{"keyboard":{"portkeydrop":{"Refresh":"Ctrl+Tab","Rename":"Ctrl+4"},"flashfxp":{"ReportSpeed":"F12","Refresh":"Ctrl+Q"}}}"#).unwrap();
        let mut map = Settings::from_json(&settings.to_json().unwrap())
            .unwrap()
            .keyboard;
        assert_eq!(map.keys(Action::Refresh), "Ctrl+Tab");
        assert_eq!(map.keys(Action::Rename), "Ctrl+4");
        assert_eq!(map.keys(Action::OtherPane), "");
        assert_eq!(map.keys(Action::ReportSpeed), "");
        map.profile = Profile::FlashFxp;
        assert_eq!(map.keys(Action::ReportSpeed), "F12");
        if cfg!(target_os = "macos") {
            assert_eq!(map.keys(Action::QueueSelected), "Ctrl+Q");
            assert_eq!(map.keys(Action::Refresh), "F5");
        } else {
            assert_eq!(map.keys(Action::Refresh), "Ctrl+Q");
            assert_eq!(map.keys(Action::QueueSelected), "");
        }
        assert_eq!(map.keys(Action::OtherPane), "Ctrl+Tab");
    }

    #[test]
    fn overrides_and_explicit_unbindings_survive_settings_round_trip() {
        let mut settings = Settings::from_json("{}").unwrap();
        let map = &mut settings.keyboard;
        assert_eq!(map.profile, Profile::PortkeyDrop);
        map.set(Action::Rename, None);
        map.set(Action::ParentUp, KeyChord::parse("Alt+P"));
        map.profile = Profile::FlashFxp;
        map.set(Action::Rename, KeyChord::parse("F12"));
        let json = settings.to_json().unwrap();
        assert!(!json.contains("Ctrl+T"));
        let mut map = Settings::from_json(&json).unwrap().keyboard;
        assert_eq!(map.keys(Action::Rename), "F12");
        map.reset_all();
        assert_eq!(map.keys(Action::Rename), "F2");
        map.profile = Profile::PortkeyDrop;
        assert_eq!(map.keys(Action::Rename), "");
        assert_eq!(map.keys(Action::ParentUp), "Alt+P");
        assert_eq!(map.keys(Action::ParentLeft), "Alt+Left");
        map.reset(Action::ParentUp);
        assert_eq!(map.keys(Action::ParentUp), "Alt+Up");
    }

    #[test]
    fn protects_typing_and_rejects_collisions_between_menu_and_list() {
        for key in [
            "F2",
            "A",
            "Tab",
            "Shift+Tab",
            "Shift+F10",
            "Escape",
            "Delete",
            "Ctrl+Bogus",
            "Ctrl+F99",
            "Win+N",
        ] {
            let mut map = Keyboard::default();
            map.set(Action::Refresh, KeyChord::parse(key));
            assert!(map.validate().is_err(), "{key}");
        }
    }

    #[test]
    fn a_bad_override_does_not_break_other_settings() {
        let settings=Settings::from_json(r#"{"display":{"show_hidden_files":true},"keyboard":{"portkeydrop":{"Refresh":"F2"},"flashfxp":{"Refresh":"F12"}}}"#).unwrap();
        assert!(settings.display.show_hidden_files);
        let mut map = settings.keyboard;
        assert_eq!(map.keys(Action::Refresh), "Ctrl+R");
        map.profile = Profile::FlashFxp;
        assert_eq!(map.keys(Action::Refresh), "F12");
    }
}
