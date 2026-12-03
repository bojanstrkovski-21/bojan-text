//! `--test-keys`: presses every shortcut shown in the menus (as Windows reports it, with
//! Shift turning `1` into `!` and so on) and writes which command each one ran to
//! `shots/keytest.txt`. Commands are only recorded, not run.

use super::keytests::KEY_TESTS;
use super::*;

pub struct KeyTestState {
    i: usize,
    phase: u8,
    results: Vec<String>,
    steps: Vec<(Modifiers, Key)>,
}

impl KeyTestState {
    pub fn new() -> Self {
        Self { i: 0, phase: 0, results: Vec::new(), steps: Vec::new() }
    }
}

fn key_from_text(t: &str) -> Option<Key> {
    let k = match t {
        "Up" => Key::ArrowUp,
        "Down" => Key::ArrowDown,
        "Left" => Key::ArrowLeft,
        "Right" => Key::ArrowRight,
        "Pageup" => Key::PageUp,
        "Pagedown" => Key::PageDown,
        "Space" => Key::Space,
        "Tab" => Key::Tab,
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "Break" => Key::Pause,
        "`" => Key::Backtick,
        "-" => Key::Minus,
        "=" => Key::Equals,
        "." => Key::Period,
        "," => Key::Comma,
        "/" => Key::Slash,
        "[" => Key::OpenBracket,
        "]" => Key::CloseBracket,
        other => return Key::from_name(other),
    };
    Some(k)
}

/// "Ctrl+K, Ctrl+B" -> [(Ctrl, K), (Ctrl, B)]
fn parse_shortcut(text: &str) -> Vec<(Modifiers, Key, bool)> {
    let mut out = Vec::new();
    for step in text.split(", ") {
        let mut mods = Modifiers::NONE;
        let parts: Vec<&str> = step.split('+').collect();
        let (key_part, mod_parts) = parts.split_last().unwrap();
        // "Ctrl+=" and "Alt+-" split cleanly; a trailing "+" key would leave an empty tail
        for m in mod_parts {
            match *m {
                "Ctrl" => mods = mods | Modifiers::COMMAND,
                "Shift" => mods = mods | Modifiers::SHIFT,
                "Alt" => mods = mods | Modifiers::ALT,
                _ => {}
            }
        }
        if let Some(k) = key_from_text(key_part) {
            out.push((mods, k, true));
        }
    }
    out
}

/// What the keyboard driver reports for Shift + key (the shifted symbol, when egui knows it).
fn logical_with_shift(k: Key) -> Key {
    match k {
        Key::Num1 => Key::Exclamationmark,
        Key::Slash => Key::Questionmark,
        Key::Equals => Key::Plus,
        Key::OpenBracket => Key::OpenCurlyBracket,
        Key::CloseBracket => Key::CloseCurlyBracket,
        Key::Semicolon => Key::Colon,
        Key::Backslash => Key::Pipe,
        other => other,
    }
}

impl App {
    pub(super) fn key_test_tick(&mut self, ctx: &egui::Context) {
        if self.key_test.is_some() {
            ctx.request_repaint();
        }
        if self.frame < 20 {
            return;
        }
        let Some(mut st) = self.key_test.take() else { return };
        let fire = |events: &mut Vec<egui::Event>, (m, k): (Modifiers, Key)| {
            let logical = if m.shift { logical_with_shift(k) } else { k };
            events.push(egui::Event::Key { key: logical, physical_key: Some(k), pressed: true, repeat: false, modifiers: m });
        };
        match st.phase {
            0 => {
                if st.i >= KEY_TESTS.len() {
                    let mut report = String::new();
                    let fails = st.results.iter().filter(|r| r.starts_with("FAIL")).count();
                    report.push_str(&format!("{} shortcuts tested, {} failed\n", KEY_TESTS.len(), fails));
                    for r in &st.results {
                        report.push_str(r);
                        report.push('\n');
                    }
                    let _ = std::fs::create_dir_all("shots");
                    let _ = std::fs::write("shots/keytest.txt", report);
                    self.viewport_cmds.push(egui::ViewportCommand::Close);
                    return;
                }
                let (sc, _) = KEY_TESTS[st.i];
                st.steps = parse_shortcut(sc).into_iter().map(|(m, k, _)| (m, k)).collect();
                self.key_log.clear();
                if st.steps.is_empty() {
                    st.results.push(format!("SKIP  {sc}: cannot parse"));
                    st.i += 1;
                } else {
                    let mut ev = Vec::new();
                    fire(&mut ev, st.steps[0]);
                    self.pending_events.extend(ev);
                    st.phase = if st.steps.len() > 1 { 1 } else { 2 };
                }
            }
            1 => {
                let mut ev = Vec::new();
                fire(&mut ev, st.steps[1]);
                self.pending_events.extend(ev);
                st.phase = 2;
            }
            _ => {
                let (sc, want) = KEY_TESTS[st.i];
                // several menu items can share one shortcut: any of their commands counts
                let accepted: Vec<&str> = KEY_TESTS.iter().filter(|(s, _)| *s == sc).map(|(_, id)| *id).collect();
                let got = self.key_log.clone();
                let ok = if want == "-" { got.is_empty() } else { got.iter().any(|g| accepted.contains(&g.as_str())) };
                st.results.push(format!("{}  {sc}  wants {want}  ran {:?}", if ok { "ok  " } else { "FAIL" }, got));
                st.i += 1;
                st.phase = 0;
                self.chord_k = None;
            }
        }
        self.key_test = Some(st);
    }
}
