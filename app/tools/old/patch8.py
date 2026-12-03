# One-off patch: shortcut ordering (most specific first), Ctrl+J chords.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new, count=1):
    assert old in s, old[:70]
    return s.replace(old, new, count)

p = 'src/app/keys.rs'
s = rd(p)
# sort the table so Ctrl+Shift+X is tried before Ctrl+X, Ctrl+Alt+Shift+X before both
s = rep(s, "        let list: Vec<(KeyboardShortcut, &str)> = vec![", "        let mut list: Vec<(KeyboardShortcut, &str)> = vec![")
s = rep(s, "        let tabs_keys = [Key::Num1,", "        // egui ignores extra Shift / Alt when matching, so the most specific shortcut goes first\n        list.sort_by_key(|(k, _)| std::cmp::Reverse(k.modifiers.alt as u8 + k.modifiers.shift as u8 + k.modifiers.command as u8));\n        let tabs_keys = [Key::Num1,")
# chord starts after the table (Ctrl+Shift+K is Delete Line, not the start of a chord)
s = rep(s, "        ctx.input_mut(|i| {\n            if i.consume_shortcut(&sc(c, Key::K)) {\n                start_chord = true;\n            }\n            for (sh, id) in &list {\n                if i.consume_shortcut(sh) {\n                    hits.push(id.to_string());\n                }\n            }",
        "        let mut start_chord_j = false;\n        ctx.input_mut(|i| {\n            for (sh, id) in &list {\n                if i.consume_shortcut(sh) {\n                    hits.push(id.to_string());\n                }\n            }\n            if i.consume_shortcut(&sc(c, Key::K)) {\n                start_chord = true;\n            }\n            if i.consume_shortcut(&sc(c, Key::J)) {\n                start_chord_j = true;\n            }")
s = rep(s, "        if start_chord {\n            self.chord_k = Some(Instant::now());", "        if start_chord_j {\n            self.chord_j = Some(Instant::now());\n        }\n        if start_chord {\n            self.chord_k = Some(Instant::now());")
# Ctrl+J second key
s = rep(s, "        // second key of a Ctrl+K chord", '''        // second key of a Ctrl+J chord (Selection ▸ Tab Selection: Focus to Left / Right)
        if let Some(t) = self.chord_j {
            self.chord_j = None;
            if t.elapsed().as_secs_f32() <= 2.0 {
                ctx.input_mut(|i| {
                    for (k, id) in [(Key::PageUp, "focus_left"), (Key::PageDown, "focus_right")] {
                        if i.consume_shortcut(&sc(c, k)) || i.consume_shortcut(&sc(n, k)) {
                            hits.push(id.to_string());
                        }
                    }
                });
            }
        }
        // second key of a Ctrl+K chord''')
wr(p, s)

p = 'src/app.rs'
s = rd(p)
s = rep(s, "    chord_k: Option<Instant>,\n", "    chord_k: Option<Instant>,\n    chord_j: Option<Instant>,\n")
s = rep(s, "            chord_k: None,\n", "            chord_k: None,\n            chord_j: None,\n")
wr(p, s)

# the clipboard / undo / select-all shortcuts are handled by the text box itself
p = 'tools/gen_keytests.py'
s = rd(p)
s = rep(s, 'skip_ids = {"exit"}', 'skip_ids = {"exit", "undo", "redo", "cut", "copy", "paste", "select_all"}  # handled by the text box itself')
wr(p, s)
print('patched8')
