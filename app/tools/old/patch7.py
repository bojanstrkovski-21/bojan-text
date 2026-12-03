# One-off patch: Shift+symbol shortcuts + --test-keys hooks.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new, count=1):
    assert old in s, old[:70]
    return s.replace(old, new, count)

# ---- app.rs
p = 'src/app.rs'
s = rd(p)
s = rep(s, "mod keys;\n", "mod keys;\nmod keytest;\nmod keytests;\n")
s = rep(s, "    last_active_id: Option<u64>,\n", "    last_active_id: Option<u64>,\n    key_test: Option<keytest::KeyTestState>,\n    key_log: Vec<String>,\n    key_dry: bool,\n")
s = rep(s, "            last_active_id: None,\n", "            last_active_id: None,\n            key_test: None,\n            key_log: Vec::new(),\n            key_dry: false,\n")
# enable from the command line
s = rep(s, "        if app.s.font_file.is_some() {",
        "        if std::env::args().any(|a| a == \"--test-keys\") {\n            app.key_test = Some(keytest::KeyTestState::new());\n            app.key_dry = true;\n        }\n        if app.s.font_file.is_some() {")
s = rep(s, "        // macros: capture typing while recording; replay a recorded macro",
        "        self.key_test_tick();\n        // macros: capture typing while recording; replay a recorded macro")
wr(p, s)

# ---- menus.rs dispatch: record only in test mode
p = 'src/app/menus.rs'
s = rd(p)
s = rep(s, "    pub(super) fn dispatch(&mut self, c: &str, ctx: &egui::Context) {\n        match c {",
        "    pub(super) fn dispatch(&mut self, c: &str, ctx: &egui::Context) {\n        if self.key_dry {\n            self.key_log.push(c.to_string());\n            return;\n        }\n        match c {")
wr(p, s)

# ---- keys.rs: normalise shifted symbols to the keys the menus name
p = 'src/app/keys.rs'
s = rd(p)
s = rep(s, "        let editor_focused = ",
        '''        // With Shift held, Windows reports the shifted symbol as the key ("!" for Shift+1,
        // "?" for Shift+/ …). The shortcuts are written the way the original's key map writes
        // them (Alt+Shift+1, Ctrl+Shift+/), so turn those symbols back into the plain keys.
        ctx.input_mut(|i| {
            for e in i.events.iter_mut() {
                if let egui::Event::Key { key, modifiers, .. } = e {
                    if modifiers.shift {
                        *key = match *key {
                            Key::Exclamationmark => Key::Num1,
                            Key::Questionmark => Key::Slash,
                            Key::Plus => Key::Equals,
                            Key::OpenCurlyBracket => Key::OpenBracket,
                            Key::CloseCurlyBracket => Key::CloseBracket,
                            Key::Colon => Key::Semicolon,
                            Key::Pipe => Key::Backslash,
                            other => other,
                        };
                    }
                }
            }
        });
        let editor_focused = ''')
wr(p, s)

# ---- main.rs
p = 'src/main.rs'
s = rd(p)
s = rep(s, "    let shot_mode = screenshot.is_some();", "    let shot_mode = screenshot.is_some() || std::env::args().any(|a| a == \"--test-keys\");")
wr(p, s)
print('patched7')
