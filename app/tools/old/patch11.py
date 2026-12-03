# One-off patch: demo switches for auto-pair typing and spell check.
import io
p = 'src/app.rs'
s = io.open(p, encoding='utf-8').read()
old = "                46 => self.pending_events.push(key(Key::Tab)),"
new = '''                46 => self.pending_events.push(key(Key::Tab)),
                50 => self.pending_events.push(key(Key::Enter)),
                54 => self.pending_events.push(egui::Event::Text("(".into())),
                58 => self.pending_events.push(egui::Event::Text("[".into())),
                62 => self.pending_events.push(egui::Event::Text("\\"".into())),
                66 => self.pending_events.push(egui::Event::Text("x".into())),
                70 => self.pending_events.push(egui::Event::Text("\\"".into())),
                74 => self.pending_events.push(egui::Event::Text("]".into())),
                78 => self.pending_events.push(egui::Event::Text(")".into())),
                82 => self.pending_events.push(key(Key::Enter)),
                86 => self.pending_events.push(egui::Event::Text("{".into())),
                90 => self.pending_events.push(key(Key::Backspace)),'''
assert old in s
s = s.replace(old, new, 1)
old2 = "        if self.shot.is_some() && self.frame == 12 && std::env::args().any(|a| a == \"--demo-find\") {"
new2 = '''        if self.shot.is_some() && self.frame == 12 && std::env::args().any(|a| a == "--demo-spell") {
            self.run("new");
            if let Some(d) = self.docs.get_mut(self.active) {
                d.text = "This is a speling mistake, and some corect words. Hello wrld!\\n// a comment with a typpo\\nlet x = \\"strng value\\";\\n".into();
                d.syntax_override = Some("Rust".into());
            }
            self.s.spell_check = true;
            self.load_dictionary();
        }
'''
assert old2 in s
s = s.replace(old2, new2 + old2, 1)
io.open(p, 'w', encoding='utf-8', newline='\n').write(s)
print('patched11')
