//! Invite codes only leave the game after a deliberate copy action.
//! Never display the whole code in a lobby or a recording.
use super::*;
use macroquad::miniquad::window::{clipboard_get, clipboard_set};

fn ctrl(key: K) -> bool {
    (is_key_down(K::LeftControl) || is_key_down(K::RightControl)) && is_key_pressed(key)
}
impl Client {
    pub(super) fn hosting_room(&self) -> bool {
        self.host.as_ref().is_some_and(|h| h.invite().is_some())
    }

    pub(super) fn host_room(&mut self) {
        self.home();
        let (host, link) = net::online(self.settings.launch, self.name.clone(), self.skin);
        self.net = Some(link);
        self.host = Some(host);
        self.panel = Panel::Wait;
    }

    fn copy_room(&mut self) {
        let Some(code) = self.host.as_ref().and_then(net::Host::invite) else {
            return;
        };
        clipboard_set(&code);
        if clipboard_get().as_deref() == Some(&code) {
            self.tell("Invite copied");
        } else {
            self.tell("Clipboard busy. Try again.");
        }
    }

    pub(super) fn share_panel(&mut self, now: f64) {
        let u = &self.ui;
        u.fade();
        u.frame(301., 146., 678., 428., NIGHT, GOLD);
        u.label("O N L I N E    /    H O S T", 640., 186., 17., GOLD);
        let ready = self.host.as_ref().and_then(net::Host::invite).is_some();
        u.label(
            if ready {
                "Your room is open"
            } else {
                "Connecting to the online relay…"
            },
            640.,
            240.,
            40.,
            CREAM,
        );
        u.label(
            "Copy the invite and send it privately to your friends.",
            640.,
            296.,
            22.,
            CREAM,
        );
        u.label(
            "They choose Join online, paste the invite and connect.",
            640.,
            328.,
            21.,
            CREAM,
        );
        u.rect(354., 365., 572., 1., 0x625542);
        u.label(
            "Anyone with the invite can join while you host.",
            640.,
            397.,
            18.,
            0xd4c4ab,
        );
        u.label(
            "Keep the game open. Press I in the plaza to return here.",
            640.,
            424.,
            18.,
            0xd4c4ab,
        );
        let status = if self.until > now {
            &self.toast
        } else if ready {
            "Copy invite"
        } else {
            "Waiting for relay…"
        };
        if ready && (u.button(status, 350., 474., 293., 56., true) || ctrl(K::C)) {
            self.copy_room();
        } else if !ready {
            u.label(status, 496., 508., 20., GOLD);
        } else if u.button("Enter plaza", 659., 474., 267., 56., false) || is_key_pressed(K::Enter)
        {
            self.panel = Panel::None;
            self.until = 0.;
        }
    }

    pub(super) fn join_panel(&mut self) {
        if ctrl(K::V) {
            self.paste_invite();
            clear_input_queue();
        } else if ctrl(K::A) || is_key_pressed(K::Delete) {
            self.buf.clear();
            self.error.clear();
            clear_input_queue();
        } else {
            let len = self.buf.len();
            self.text_entry(90);
            if self.buf.len() != len {
                self.error.clear()
            }
        }
        let u = &self.ui;
        u.frame(280., 134., 720., 452., NIGHT, GOLD);
        u.label("M U L T I P L A Y E R", 640., 176., 17., GOLD);
        u.label("Join online", 640., 229., 48., CREAM);
        u.label(
            "Ask your host to copy an invite from their plaza.",
            640.,
            279.,
            21.,
            CREAM,
        );
        u.frame(330., 322., 428., 59., BLUE, 0xad905f);
        let valid = net::valid_invite(&self.buf);
        let (line, tint): (String, u32) = if self.buf.is_empty() {
            ("Paste an invite with Ctrl + V".into(), 0xbaa98e)
        } else if valid {
            ("Invite ready".into(), 0xaddbb9)
        } else {
            (
                format!("Invite    /    {} characters", self.buf.chars().count()),
                CREAM,
            )
        };
        u.label(&line, 544., 352., 20., tint);
        if u.button("Paste invite", 775., 322., 175., 59., false) {
            self.paste_invite();
            return;
        }
        if !self.error.is_empty() {
            u.label(&self.error, 640., 411., 18., 0xffad8f)
        } else {
            u.label(
                "Only join people you trust. Other players can read room chat.",
                640.,
                411.,
                17.,
                0xbfae98,
            )
        }
        if u.button("Back", 330., 466., 243., 58., false) {
            self.home()
        } else if u.button("Connect", 590., 466., 360., 58., true) || is_key_pressed(K::Enter) {
            match net::join_invite(&self.buf, self.name.clone(), self.skin) {
                Ok(link) => {
                    self.home();
                    self.net = Some(link);
                    self.panel = Panel::Wait
                }
                Err(why) => self.error = why.to_owned(),
            }
        }
        self.ui.label(
            "Use the same game version as the host.",
            640.,
            552.,
            16.,
            0xcbbda9,
        );
    }

    fn paste_invite(&mut self) {
        self.buf.clear();
        if let Some(text) = clipboard_get().filter(|v| net::valid_invite(v)) {
            self.buf = text.trim().to_owned();
            self.error.clear();
        } else {
            self.error = "No valid invite on the clipboard. Copy the full EV1- code.".into();
        }
    }

    pub(super) fn lan_panel(&mut self) {
        if ctrl(K::V) {
            if let Some(text) = clipboard_get().filter(|v| v.len() <= 255 && !v.starts_with("EV1-"))
            {
                self.buf = text.trim().to_owned();
            }
            clear_input_queue();
        } else {
            self.text_entry(255)
        }
        let u = &self.ui;
        u.frame(294., 143., 692., 434., NIGHT, GOLD);
        u.label("LAN and direct play", 640., 208., 41., GOLD);
        u.label(
            "Use a trusted network. Direct TCP chat is unencrypted.",
            640.,
            262.,
            20.,
            CREAM,
        );
        u.label(
            "Enter a host name or IP. The default port is 39815.",
            640.,
            294.,
            18.,
            0xcab798,
        );
        u.frame(347., 335., 586., 53., BLUE, 0x7196b9);
        let line = if self.buf.is_empty() {
            &self.addr
        } else {
            &self.buf
        };
        u.label(
            &format!(
                "{}_",
                line.chars()
                    .rev()
                    .take(41)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>()
            ),
            640.,
            362.,
            21.,
            CREAM,
        );
        if u.button("Host LAN", 346., 423., 283., 51., false) {
            self.direct(true)
        } else if u.button("Connect", 650., 423., 284., 51., true) || is_key_pressed(K::Enter) {
            if !self.buf.trim().is_empty() {
                self.addr = self.buf.trim().to_owned()
            }
            self.direct(false)
        } else if u.button("Back", 531., 493., 218., 44., false) {
            self.home()
        }
    }
}
