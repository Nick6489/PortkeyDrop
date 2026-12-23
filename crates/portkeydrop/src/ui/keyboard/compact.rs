//! One-page wx-utils form when the standard editor would extend off screen.
use super::*;
use crate::ui::keys;
use std::{cell::RefCell, rc::Rc};

fn row(map: &Editor, action: Action) -> String {
    let key = map
        .chord(0, action)
        .map(|c| c.to_display_string())
        .unwrap_or_else(|| "Unassigned".into());
    format!(
        "{} — {} — {key}",
        action.spec().section,
        map.action_name(action)
    )
}

fn bind_capture(capture: TextCtrl, status: StaticText) {
    capture.on_key_down(move |event| {
        let WindowEventData::Keyboard(ref key) = event else {
            event.skip(true);
            return;
        };
        let code = key.get_key_code().unwrap_or_default();
        let ctrl = key.cmd_down();
        let alt = key.alt_down();
        let shift = key.shift_down();
        if code == keys::ESCAPE || (!ctrl && !alt && (code == keys::TAB || code == keys::RETURN)) {
            event.skip(true);
            return;
        }
        let chord = if code == keys::INSERT {
            Some(KeyChord::new(ctrl, alt, shift, "Insert"))
        } else {
            KeyChord::from_key_code(code, ctrl, alt, shift)
        };
        if let Some(chord) = chord {
            capture.set_value(&chord.to_shortcut_string());
            live_region::announce(status, &format!("Detected {}", chord.to_display_string()));
            event.skip(false);
        } else {
            event.skip(true);
        }
    });
}

#[derive(Clone, Copy)]
enum Edit {
    Set,
    Clear,
    Reset,
    ResetAll,
}

pub(super) fn prompt(parent: &Dialog, editor: Editor, size: Size) -> Option<Keyboard> {
    let dialog = Dialog::builder(
        parent,
        &format!("Customize Keyboard Shortcuts — {}", editor.0.profile.name()),
    )
    .with_size(size.width, size.height)
    .with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
    .build();
    let form = wx_utils::form::Form::new(dialog);
    let list = form.labeled_above("&Shortcuts:", true, |p| ListBox::builder(p).build());
    list.set_name("Shortcuts");
    let actions: Vec<_> = (0..editor.tabs().len())
        .flat_map(|i| editor.actions(i))
        .collect();
    for &action in &actions {
        list.append(&row(&editor, action));
    }
    list.set_selection(0, true);
    let capture = form.labeled("&New shortcut:", |p| {
        TextCtrl::builder(p)
            .with_style(TextCtrlStyle::ReadOnly)
            .build()
    });
    // wxMSW skips single-line read-only fields during Tab navigation by default.
    capture.enable_focus_from_keyboard();
    capture.set_name("New shortcut, press a key combination");
    let status = form.add(|p| {
        StaticText::builder(p)
            .with_label("Press a combination in New shortcut, then choose Set.")
            .build()
    });
    let _ = live_region::set_live_region(&status);
    list.on_selection_changed(move |_| capture.set_value(""));
    bind_capture(capture, status);
    let map = Rc::new(RefCell::new(editor));
    let actions = Rc::new(actions);
    let buttons = BoxSizer::builder(Orientation::Horizontal).build();
    let padding = wx_utils::dialog_padding(&dialog);
    for (label, edit) in [
        ("Se&t", Edit::Set),
        ("&Clear", Edit::Clear),
        ("&Reset", Edit::Reset),
        ("Reset &All", Edit::ResetAll),
    ] {
        let button = Button::builder(&dialog).with_label(label).build();
        button.set_name(&label.replace('&', ""));
        buttons.add(&button, 0, SizerFlag::Right, padding);
        let map = map.clone();
        let actions = actions.clone();
        button.on_click(move |_| {
            let Some(index) = list.get_selection() else {
                return;
            };
            let Some(&action) = actions.get(index as usize) else {
                return;
            };
            let mut draft = map.borrow().clone();
            match edit {
                Edit::Set => {
                    let Some(chord) = KeyChord::parse(&capture.get_value()) else {
                        capture.set_focus();
                        return;
                    };
                    draft.set_chord(0, action, Some(chord));
                }
                Edit::Clear => draft.set_chord(0, action, None),
                Edit::Reset => draft.reset_action(0, action),
                Edit::ResetAll => draft.reset_all(0),
            }
            if let Err(message) = draft.0.validate() {
                crate::ui::prompts::error(&dialog, "Shortcut unavailable", &message);
                capture.set_focus();
                return;
            }
            for (i, &entry) in actions.iter().enumerate() {
                list.set_string(i as u32, &row(&draft, entry));
            }
            list.set_selection(index, true);
            capture.set_value("");
            *map.borrow_mut() = draft;
            list.set_focus();
        });
    }
    form.sizer()
        .add_sizer(&buttons, 0, SizerFlag::Left | SizerFlag::Top, padding);
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, "OK");
    ok.set_name("OK");
    cancel.set_name("Cancel");
    wx_utils::add_ok_cancel_footer(form.sizer(), ok, cancel);
    dialog.set_sizer(form.sizer(), true);
    dialog.centre();
    list.set_focus();
    let result = (dialog.show_modal() == ID_OK).then(|| map.borrow().0.clone());
    dialog.destroy();
    result
}
