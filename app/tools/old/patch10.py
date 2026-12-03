# One-off patch: auto-pair brackets/quotes + spell check (from the original's key map and settings).
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new, count=1):
    assert old in s, old[:80]
    return s.replace(old, new, count)

# ------------------------------------------------------------------ main.rs
p = 'src/main.rs'
s = rd(p)
s = rep(s, "mod markdown;\n", "mod markdown;\nmod spell;\n")
wr(p, s)

# ------------------------------------------------------------------ textops.rs
p = 'src/textops.rs'
s = rd(p)
AUTO = '''/// Auto-pairing, from Default (Windows).sublime-keymap ("Auto-pair quotes / brackets",
/// `auto_match_enabled` = true by default). Returns the edit for typing `ch`, or None to
/// let the character be typed normally.
/// * selection + opener  -> wrap the selection (the selection stays inside);
/// * quotes: pair when the text after the cursor starts with tab, space, `)`, `]`, `}`, `>`
///   or the line end, and the text before does not end with the quote, a letter, digit or `_`;
///   typing the closing quote in front of the same quote moves over it;
/// * `(` and `[`: pair when what follows is tab, space, `)`, `]`, `;`, `}` or the line end;
///   `{`: the same without `;`;
/// * `)`, `]`, `}` in front of the same character moves over it.
pub fn auto_pair(text: &str, lo: usize, hi: usize, ch: char) -> Option<Out> {
    let c: Vec<char> = text.chars().collect();
    let close = match ch {
        '"' => '"',
        '\\'' => '\\'',
        '(' => ')',
        '[' => ']',
        '{' => '}',
        ')' | ']' | '}' => {
            if lo == hi && c.get(lo) == Some(&ch) {
                return Some(Out { text: text.to_string(), sel: (lo + 1, lo + 1) });
            }
            return None;
        }
        _ => return None,
    };
    if lo != hi {
        let mut out: String = c[..lo].iter().collect();
        out.push(ch);
        out.extend(c[lo..hi].iter());
        out.push(close);
        out.extend(c[hi..].iter());
        return Some(Out { text: out, sel: (lo + 1, hi + 1) });
    }
    let prev = lo.checked_sub(1).map(|i| c[i]);
    let next = c.get(lo).copied();
    let quote = ch == '"' || ch == '\\'';
    if quote {
        // typing the closing quote of a string: move over it
        if next == Some(ch) {
            let before = c[line_start(&c, lo)..lo].iter().filter(|x| **x == ch).count();
            if before % 2 == 1 {
                return Some(Out { text: text.to_string(), sel: (lo + 1, lo + 1) });
            }
        }
        let follow_ok = next.map(|n| matches!(n, '\\t' | ' ' | ')' | ']' | '}' | '>' | '\\n')).unwrap_or(true);
        let prev_bad = prev.map(|p| p == ch || p.is_ascii_alphanumeric() || p == '_').unwrap_or(false);
        if !(follow_ok && !prev_bad) {
            return None;
        }
    } else {
        let follow_ok = next
            .map(|n| match ch {
                '{' => matches!(n, '\\t' | ' ' | ')' | ']' | '}' | '\\n'),
                _ => matches!(n, '\\t' | ' ' | ')' | ']' | ';' | '}' | '\\n'),
            })
            .unwrap_or(true);
        if !follow_ok {
            return None;
        }
    }
    let mut out: String = c[..lo].iter().collect();
    out.push(ch);
    out.push(close);
    out.extend(c[lo..].iter());
    Some(Out { text: out, sel: (lo + 1, lo + 1) })
}

/// Backspace between an auto-inserted pair deletes both ("Delete Left Right" macro).
pub fn pair_backspace(text: &str, lo: usize, hi: usize) -> Option<Out> {
    if lo != hi || lo == 0 {
        return None;
    }
    let c: Vec<char> = text.chars().collect();
    let (p, n) = (c[lo - 1], *c.get(lo)?);
    let pair = matches!((p, n), ('(', ')') | ('[', ']') | ('{', '}') | ('"', '"') | ('\\'', '\\''));
    if !pair {
        return None;
    }
    Some(Out { text: splice(&c, lo - 1, lo + 1, ""), sel: (lo - 1, lo - 1) })
}

'''
marker = "/// Enter key (Default (Windows).sublime-keymap)"
assert marker in s
s = s.replace(marker, AUTO + marker, 1)
TESTS = '''    #[test]
    fn auto_pair_rules() {
        assert_eq!(auto_pair("", 0, 0, '(').unwrap().text, "()");
        assert!(auto_pair("a", 1, 1, '"').is_none());
        // after a letter a quote is not paired (it may be an apostrophe)
        assert!(auto_pair("it", 2, 2, '\\'').is_none());
        // typing ) in front of ) moves over it
        let o = auto_pair("()", 1, 1, ')').unwrap();
        assert_eq!((o.text.as_str(), o.sel), ("()", (2, 2)));
        // selection is wrapped
        assert_eq!(auto_pair("abc", 0, 3, '[').unwrap().text, "[abc]");
        // backspace removes the pair
        assert_eq!(pair_backspace("{}", 1, 1).unwrap().text, "");
        // no pair before a word character
        assert!(auto_pair("x", 0, 0, '(').is_none());
    }
'''
m2 = "    #[test]\n    fn enter_rules() {"
assert m2 in s
s = s.replace(m2, TESTS + m2, 1)
wr(p, s)

# ------------------------------------------------------------------ highlight.rs
p = 'src/highlight.rs'
s = rd(p)
s += '''
/// Misspelled words (byte ranges), checking only the text the original's default
/// `spelling_selector` covers (comments, strings, markup.raw, plain text).
pub fn misspellings(text: &str, syntax: &SyntaxReference, ss: &SyntaxSet, dict: &crate::spell::Dict) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    walk_scopes(text, syntax, ss, |_, a, b, stack| {
        if a < b {
            let sc = scope_strings(stack);
            if crate::spell::is_checked(&sc) {
                let mut ws = Vec::new();
                crate::spell::words(&text[a..b], a, &mut ws);
                for (x, y) in ws {
                    let w = text[x..y].trim_matches(|c| c == '\\'' || c == '\\u{2019}');
                    if w.chars().count() >= 2 && !dict.ok(w) {
                        out.push((x, y));
                    }
                }
            }
        }
        out.len() < 5000
    });
    out
}
'''
wr(p, s)

# ------------------------------------------------------------------ editor.rs
p = 'src/editor.rs'
s = rd(p)
s = rep(s, "    pub rulers: &'a [usize],", "    pub rulers: &'a [usize],\n    /// misspelled words (byte ranges) to underline\n    pub spell: &'a [(usize, usize)],")
s = rep(s, "    for f in finds {\n        cuts.push(f.0);\n        cuts.push(f.1);\n    }\n    cuts.sort_unstable();",
        "    for f in finds {\n        cuts.push(f.0);\n        cuts.push(f.1);\n    }\n    for r in cfg.spell {\n        cuts.push(r.0);\n        cuts.push(r.1);\n    }\n    cuts.sort_unstable();")
s = rep(s, "        let j = finds.partition_point(|m| m.0 <= a);",
        "        let sp = cfg.spell.partition_point(|m| m.0 <= a);\n        if sp > 0 && a < cfg.spell[sp - 1].1 {\n            f.underline = Stroke::new(1.5, Color32::from_rgb(0xf0, 0x5d, 0x5d));\n        }\n        let j = finds.partition_point(|m| m.0 <= a);")
wr(p, s)

# ------------------------------------------------------------------ app.rs
p = 'src/app.rs'
s = rd(p)
s = rep(s, "    pub show_problems: bool,\n    pub show_tabs: bool,", "    pub show_problems: bool,\n    /// spell_check (default false) and dictionary (default en_US), from Preferences.sublime-settings\n    pub spell_check: bool,\n    pub dictionary: String,\n    /// auto_match_enabled (default true): auto-close brackets and quotes\n    pub auto_match: bool,\n    pub show_tabs: bool,")
s = rep(s, "            show_problems: false,\n            show_tabs: true,", "            show_problems: false,\n            spell_check: false,\n            dictionary: \"en_US\".into(),\n            auto_match: true,\n            show_tabs: true,")
s = rep(s, "    pub group: usize,\n", "    pub group: usize,\n    /// misspelled words: (text hash, byte ranges)\n    pub spell: (u64, Vec<(usize, usize)>),\n")
s = rep(s, "            group: self.focus_group.min(self.groups.saturating_sub(1)),\n", "            group: self.focus_group.min(self.groups.saturating_sub(1)),\n            spell: (0, Vec::new()),\n")
s = rep(s, "    key_dry: bool,\n", "    key_dry: bool,\n    spell_dict: Option<Arc<spell::Dict>>,\n    spell_rx: Option<Receiver<Option<spell::Dict>>>,\n    spell_dicts: Vec<(String, PathBuf, String)>,\n")
s = rep(s, "            key_dry: false,\n", "            key_dry: false,\n            spell_dict: None,\n            spell_rx: None,\n            spell_dicts: Vec::new(),\n")
s = rep(s, "use syntect::parsing::SyntaxSet;\n", "use syntect::parsing::SyntaxSet;\nuse crate::spell;\n")
# poll the dictionary loader + start it when the setting is on
s = rep(s, "        self.key_test_tick(&ctx);",
        '''        if let Some(rx) = &self.spell_rx {
            if let Ok(d) = rx.try_recv() {
                self.spell_rx = None;
                match d {
                    Some(d) => {
                        self.log(format!("Spell check: {} ({} words and forms)", d.name, d.len()));
                        self.spell_dict = Some(Arc::new(d));
                        for doc in self.docs.iter_mut() {
                            doc.spell.0 = 0;
                        }
                    }
                    None => {
                        self.s.spell_check = false;
                        self.log("Spell check: the dictionary could not be loaded");
                    }
                }
            } else {
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
        }
        if self.s.spell_check && self.spell_dict.is_none() && self.spell_rx.is_none() && self.shot.is_none() {
            self.load_dictionary();
        }
        self.key_test_tick(&ctx);''')
wr(p, s)

# ------------------------------------------------------------------ features.rs: commands
p = 'src/app/features.rs'
s = rd(p)
s = rep(s, '            "reindent" => ', '''            "toggle_spell" => {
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
            "reindent" => ''')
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
