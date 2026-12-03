# One-off patch: auto-pair brackets/quotes + spell check (from the original's key map and settings).
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new, count=1):
    assert old in s, old[:80]
    return s.replace(old, new, count)

# ------------------------------------------------------------------ features.rs: commands
p = 'src/app/features.rs'
s = rd(p)
s = rep(s, '            "reindent" =>', '''            "toggle_spell" => {
                self.s.spell_check = !self.s.spell_check;
                if self.s.spell_check && self.spell_dict.is_none() {
                    self.load_dictionary();
                }
            }
            _ if id.starts_with("dict:") => {
                self.s.dictionary = id[5..].to_string();
                self.s.spell_check = true;
                self.spell_dict = None;
                self.spell_rx = None;
                self.load_dictionary();
            }
            "next_misspelling" | "prev_misspelling" => {
                let (lo, hi) = self.sel();
                let Some(d) = self.docs.get(self.active) else { return true };
                let ranges = d.spell.1.clone();
                if ranges.is_empty() {
                    self.log("No misspelled words");
                    return true;
                }
                let cur = char_to_byte(&d.text, if id == "next_misspelling" { hi } else { lo });
                let pick = if id == "next_misspelling" {
                    ranges.iter().find(|r| r.0 >= cur && !(r.0 == cur && lo != hi)).or(ranges.first())
                } else {
                    ranges.iter().rev().find(|r| r.1 <= cur).or(ranges.last())
                };
                if let Some(&(a, b)) = pick {
                    let (ca, cb) = (byte_to_char(&d.text, a), byte_to_char(&d.text, b));
                    self.select(ca, cb);
                }
            }
            "reindent" =>''')
s = rep(s, "    pub(super) fn block_comment_tokens", '''    /// Load the dictionary named in `dictionary` (default en_US) from the Sublime
    /// `Language - English` package, in the background.
    pub(super) fn load_dictionary(&mut self) {
        let dirs = highlight::default_package_dirs();
        let stem = self.s.dictionary.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let found = spell::find_dictionaries(&dirs);
            let d = found.iter().find(|(_, _, s)| *s == stem).or(found.first()).and_then(|(label, pkg, s)| spell::load(pkg, s, label));
            let _ = tx.send(d);
        });
        self.spell_rx = Some(rx);
    }

    pub(super) fn block_comment_tokens''')
wr(p, s)

# ------------------------------------------------------------------ ui.rs: compute ranges, pass to the editor
p = 'src/app/ui.rs'
s = rd(p)
s = rep(s, "        self.modified_range(idx);\n        let syntax = ",
        "        self.modified_range(idx);\n        let syntax = ")
s = rep(s, "        let bookmarks = self.docs[idx].bookmarks.clone();",
        '''        // misspelled words (View ▸ Spell Check): recomputed when the text changes
        if self.s.spell_check {
            if let Some(dict) = self.spell_dict.clone() {
                let h = hash_text(&self.docs[idx].text);
                if self.docs[idx].spell.0 != h && self.docs[idx].text.len() < 600_000 {
                    let ranges = highlight::misspellings(&self.docs[idx].text, syntax, &self.syntax_set, &dict);
                    self.docs[idx].spell = (h, ranges);
                }
            }
        } else if !self.docs[idx].spell.1.is_empty() {
            self.docs[idx].spell = (0, Vec::new());
        }
        let spell_ranges = if self.s.spell_check { self.docs[idx].spell.1.clone() } else { Vec::new() };
        let bookmarks = self.docs[idx].bookmarks.clone();''')
s = rep(s, "            rulers: &rulers,", "            rulers: &rulers,\n            spell: &spell_ranges,")
wr(p, s)

# ------------------------------------------------------------------ menus.rs
p = 'src/app/menus.rs'
s = rd(p)
s = rep(s, '''                let nospell = "No spelling dictionaries in this version yet";
                off(ui, "Spell Check", "F6", nospell);
                off(ui, "Next Misspelling", "Ctrl+F6", nospell);
                off(ui, "Prev Misspelling", "Ctrl+Shift+F6", nospell);
                ui.menu_button("Dictionary", |ui| {
                    off(ui, "English (American)", "", nospell);
                });''', '''                check(ui, "Spell Check", "F6", self.s.spell_check, "toggle_spell", &mut cmd);
                if self.s.spell_check && has_misspellings {
                    item(ui, "Next Misspelling", "Ctrl+F6", "next_misspelling", &mut cmd);
                    item(ui, "Prev Misspelling", "Ctrl+Shift+F6", "prev_misspelling", &mut cmd);
                } else {
                    off(ui, "Next Misspelling", "Ctrl+F6", "Turn Spell Check on first (F6); nothing is misspelled yet");
                    off(ui, "Prev Misspelling", "Ctrl+Shift+F6", "Turn Spell Check on first (F6); nothing is misspelled yet");
                }
                ui.menu_button("Dictionary", |ui| {
                    if spell_dicts.is_empty() {
                        off(ui, "English (American)", "", "The Language - English package was not found");
                    }
                    for (label, stem) in &spell_dicts {
                        check(ui, label, "", self.s.dictionary == *stem, &format!("dict:{stem}"), &mut cmd);
                    }
                });''')
s = rep(s, "        let tab_titles: Vec<String> =", '''        let has_misspellings = self.docs.get(self.active).map(|d| !d.spell.1.is_empty()).unwrap_or(false);
        let spell_dicts: Vec<(String, String)> = spell::find_dictionaries(&highlight::default_package_dirs()).into_iter().map(|(l, _, s)| (l, s)).collect();
        let tab_titles: Vec<String> =''')
wr(p, s)

# ------------------------------------------------------------------ keys.rs
p = 'src/app/keys.rs'
s = rd(p)
s = rep(s, "            (sc(n, Key::F9), \"sort_lines\"),", "            (sc(n, Key::F9), \"sort_lines\"),\n            (sc(c, Key::F6), \"next_misspelling\"),\n            (sc(n, Key::F6), \"toggle_spell\"),")
s = rep(s, "            (sc(c, Key::F9), \"sort_case\"),", "            (sc(c, Key::F9), \"sort_case\"),\n            (sc(cs, Key::F6), \"prev_misspelling\"),")
# auto-pair: typed characters and Backspace
s = rep(s, "        let mut enter_key = false;", '''        let mut enter_key = false;
        // Auto-pair (auto_match_enabled): handled before the text box sees the characters
        if editor_focused && self.s.auto_match {
            let typed: Vec<String> = ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Text(t) = e { Some(t.clone()) } else { None }).collect());
            for t in typed {
                let mut it = t.chars();
                let (Some(ch), None) = (it.next(), it.next()) else { continue };
                if !"\\"'()[]{}".contains(ch) {
                    continue;
                }
                let (lo, hi) = self.sel();
                let op = self.docs.get(self.active).and_then(|d| crate::textops::auto_pair(&d.text, lo, hi, ch));
                if let Some(o) = op {
                    ctx.input_mut(|i| {
                        if let Some(pos) = i.events.iter().position(|e| matches!(e, egui::Event::Text(x) if *x == t)) {
                            i.events.remove(pos);
                        }
                    });
                    self.edit_active(move |_, _, _| Some(o));
                    break;
                }
            }
        }
        let pair_bs = if editor_focused && self.s.auto_match {
            let (lo, hi) = self.sel();
            self.docs.get(self.active).and_then(|d| crate::textops::pair_backspace(&d.text, lo, hi))
        } else {
            None
        };
        let mut pair_bs_hit = false;''')
s = rep(s, "            if editor_focused {\n                if i.consume_shortcut(&sc(c, Key::Backspace)) {", "            if pair_bs.is_some() && i.consume_key(n, Key::Backspace) {\n                pair_bs_hit = true;\n            }\n            if editor_focused {\n                if i.consume_shortcut(&sc(c, Key::Backspace)) {")
s = rep(s, "        if enter_key {", "        if pair_bs_hit {\n            if let Some(o) = pair_bs {\n                self.edit_active(move |_, _, _| Some(o));\n            }\n        }\n        if enter_key {")
wr(p, s)
print('patched10')
