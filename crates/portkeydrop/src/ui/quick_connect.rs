//! Quick Connect dialog.

use wxdragon::prelude::*;

use portkeydrop_core::protocols::{Protocol, SUPPORTED_PROTOCOL_VALUES};

use super::main_frame::MainFrame;
use portkeydrop_core::protocols::{ConnectionInfo, HostKeyPolicy};

pub(super) fn show(frame: &MainFrame, previous: Option<ConnectionInfo>) -> Option<ConnectionInfo> {
    let defaults = frame.state.borrow().settings.connection.clone();
    let mut info = previous.unwrap_or_else(|| ConnectionInfo {
        protocol: defaults.protocol.parse().unwrap_or(Protocol::Sftp),
        ftp_explicit_ssl: defaults.ftp_explicit_ssl,
        timeout: defaults.timeout,
        keepalive: defaults.keepalive,
        passive_mode: defaults.passive_mode,
        host_key_policy: HostKeyPolicy::from_setting(&defaults.verify_host_keys),
        ..ConnectionInfo::default()
    });
    let parent = &frame.frame;
    let dialog = Dialog::builder(parent, "Quick Connect")
        .with_size(480, 330)
        .with_style(DialogStyle::DefaultDialogStyle | DialogStyle::ResizeBorder)
        .build();
    let form = wx_utils::form::Form::new(dialog);
    let host = form.labeled("&Host:", |p| TextCtrl::builder(p).build());
    host.set_name("Host");
    let protocol = form.labeled("&Protocol:", |p| Choice::builder(p).build());
    for name in SUPPORTED_PROTOCOL_VALUES {
        protocol.append(name);
    }
    protocol.set_name("Protocol");
    let default_protocol = info.protocol;
    host.set_value(&info.host);
    let selected = SUPPORTED_PROTOCOL_VALUES
        .iter()
        .position(|name| *name == default_protocol.as_str())
        .unwrap_or(0);
    protocol.set_selection(selected as u32);
    let port = form.labeled("P&ort:", |p| TextCtrl::builder(p).build());
    port.set_name("Port");
    let username = form.labeled("&Username:", |p| TextCtrl::builder(p).build());
    username.set_name("Username");
    let password = form.labeled("Pass&word:", |p| {
        TextCtrl::builder(p)
            .with_style(TextCtrlStyle::Password)
            .build()
    });
    password.set_name("Password");
    let explicit_ssl = form.add(|p| {
        CheckBox::builder(p)
            .with_label("Use SS&L (AUTH SSL)")
            .build()
    });
    explicit_ssl.set_name("Use SSL (AUTH SSL) with FTP");
    explicit_ssl.set_value(info.ftp_explicit_ssl);
    explicit_ssl.enable(default_protocol == Protocol::Ftp);
    username.set_value(&info.username);
    let initial_port = if info.port == 0 {
        default_protocol.default_port(info.ftp_explicit_ssl)
    } else {
        info.port
    };
    port.set_value(&initial_port.to_string());
    let selected_protocol = move || {
        protocol
            .get_string_selection()
            .unwrap_or_default()
            .parse::<Protocol>()
            .unwrap_or(Protocol::Sftp)
    };
    protocol.on_selection_changed(move |_| {
        let current = selected_protocol();
        explicit_ssl.enable(current == Protocol::Ftp);
        port.set_value(
            &current
                .default_port(current == Protocol::Ftp && explicit_ssl.is_checked())
                .to_string(),
        );
    });
    let (ok, cancel) = wx_utils::build_ok_cancel_buttons(&dialog, "&Connect");
    ok.set_name("Connect");
    cancel.set_name("Cancel");
    wx_utils::add_ok_cancel_footer(form.sizer(), ok, cancel);
    dialog.set_sizer(form.sizer(), true);
    ok.on_click(move |_| {
        if host.get_value().trim().is_empty() {
            super::prompts::error(&dialog, "Cannot connect", "Enter a server address.");
            host.set_focus();
        } else if !port.get_value().trim().is_empty()
            && port.get_value().trim().parse::<u16>().is_err()
        {
            super::prompts::error(
                &dialog,
                "Cannot connect",
                "Enter a port number from 0 to 65535.",
            );
            port.set_focus();
        } else {
            dialog.end_modal(ID_OK);
        }
    });
    dialog.centre();
    host.set_focus();
    let result = (dialog.show_modal() == ID_OK).then(|| {
        info.protocol = selected_protocol();
        info.host = host.get_value().trim().to_owned();
        info.port = port.get_value().trim().parse().unwrap_or(0);
        info.username = username.get_value().trim().to_owned();
        info.password = password.get_value();
        info.key_path.clear();
        info.ftp_explicit_ssl = info.protocol == Protocol::Ftp && explicit_ssl.is_checked();
        info
    });
    dialog.destroy();
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_connect_offers_every_supported_protocol() {
        // The picker is built from this list, so a protocol missing here would
        // be unreachable from Quick Connect.
        assert_eq!(SUPPORTED_PROTOCOL_VALUES.len(), 4);
        assert!(SUPPORTED_PROTOCOL_VALUES.contains(&"sftp"));
        assert!(SUPPORTED_PROTOCOL_VALUES.contains(&"webdav"));
    }

    #[test]
    fn the_default_protocol_is_listed_first() {
        // It is what the picker selects on a fresh install.
        assert_eq!(SUPPORTED_PROTOCOL_VALUES[0], "sftp");
    }
}
