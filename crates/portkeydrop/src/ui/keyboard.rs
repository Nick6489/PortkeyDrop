//! Shortcut editor adapters. The settings page owns both profile drafts.
use portkeydrop_core::shortcuts::{Action, KeyChord, Keyboard, Scope, SHORTCUTS};
use wx_utils::shortcuts::{ShortcutModel, TabScope};
use wxdragon::prelude::*;

#[derive(Clone)]
struct Editor(Keyboard);

impl ShortcutModel for Editor {
    type Action = Action;

    fn tabs(&self) -> Vec<String> {
        let mut names = Vec::new();
        for item in SHORTCUTS.iter().filter(|s| s.scope != Scope::Fixed) {
            if !names.iter().any(|name| name == item.section) {
                names.push(item.section.to_string());
            }
        }
        names
    }

    fn tab_scope(&self, _: usize) -> TabScope {
        TabScope::Mode(0)
    }

    fn actions(&self, tab: usize) -> Vec<Action> {
        let section = &self.tabs()[tab];
        SHORTCUTS
            .iter()
            .filter(|s| s.scope != Scope::Fixed && s.section == section)
            .map(|s| s.action)
            .collect()
    }

    fn action_name(&self, action: Action) -> String {
        let spec = action.spec();
        if spec.scope == Scope::List {
            format!("{} (file lists)", spec.description)
        } else {
            spec.description.into()
        }
    }

    fn chord(&self, _: usize, action: Action) -> Option<KeyChord> {
        self.0.chord(action)
    }
    fn set_chord(&mut self, _: usize, action: Action, chord: Option<KeyChord>) {
        self.0.set(action, chord);
    }
    fn reset_action(&mut self, _: usize, action: Action) {
        self.0.reset(action);
    }
    fn reset_all(&mut self, _: usize) {
        self.0.reset_all();
    }
}

pub(super) fn edit(parent: &Dialog, initial: Keyboard) -> Option<Keyboard> {
    let mut editor = Editor(initial);
    // wx-utils 0.5.3 passes already-scaled dimensions to DialogBuilder,
    // which also scales them. Compare builder inputs to the work area in DIP.
    let available = Display::from_window(parent)
        .map(|display| {
            let area = display.client_area();
            parent.to_dip(Size::new(area.width, area.height))
        })
        .unwrap_or_else(|| parent.get_size());
    let requested = Size::new(parent.from_dip_int(600), parent.from_dip_int(560));
    if requested.width > available.width || requested.height > available.height {
        return compact::prompt(
            parent,
            editor,
            Size::new(640.min(available.width), 500.min(available.height)),
        );
    }
    loop {
        editor = wx_utils::shortcuts::prompt_for_shortcuts(parent, &editor)?;
        match editor.0.validate() {
            Ok(()) => return Some(editor.0),
            Err(message) => super::prompts::error(parent, "Shortcut unavailable", &message),
        }
    }
}

mod compact;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn editor_exposes_each_editable_slot_once() {
        let editor = Editor(Keyboard::default());
        let actions: Vec<_> = (0..editor.tabs().len())
            .flat_map(|i| editor.actions(i))
            .collect();
        for item in SHORTCUTS {
            assert_eq!(
                actions.iter().filter(|&&a| a == item.action).count(),
                usize::from(item.scope != Scope::Fixed)
            );
        }
    }
}
