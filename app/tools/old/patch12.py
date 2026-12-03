# One-off patch: multiple cursors + the remaining keys of the original's key map.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new, count=1):
    assert old in s, old[:90]
    return s.replace(old, new, count)

# ---------------------------------------------------------------- multi.rs: Newline edit
p = 'src/multi.rs'
s = rd(p)
s = rep(s, "    WordBackspace,\n    WordDelete,\n}", "    WordBackspace,\n    WordDelete,\n    /// Enter: a newline that copies the indent of each selection's line\n    Newline,\n}")
s = rep(s, "            Edit::Type(t) => (lo, hi, t.clone()),",
        "            Edit::Type(t) => (lo, hi, t.clone()),\n            Edit::Newline => {\n                let ls = line_start(&c, lo);\n                let ind: String = c[ls..].iter().take_while(|x| **x == ' ' || **x == '\\t').take(lo - ls).collect();\n                (lo, hi, format!(\"\\n{ind}\"))\n            }")
wr(p, s)

# ---------------------------------------------------------------- main.rs
p = 'src/main.rs'
s = rd(p)
s = rep(s, "mod markdown;\n", "mod markdown;\nmod multi;\n")
wr(p, s)

# ---------------------------------------------------------------- editor.rs
p = 'src/editor.rs'
s = rd(p)
s = rep(s, "    pub mm_grab: Option<f32>,\n}", "    pub mm_grab: Option<f32>,\n    /// further selections besides the text box's own cursor (multiple cursors)\n    pub extra: Vec<crate::multi::Sel>,\n    /// hash of the text the extra selections belong to (they are dropped when it changes)\n    pub extra_hash: u64,\n}")
# stale check at the start of editor_view
s = rep(s, "    let te_id = id.with(\"te\");\n", "    let te_id = id.with(\"te\");\n    if !vs.extra.is_empty() && vs.extra_hash != hash_text(text) {\n        vs.extra.clear();\n    }\n    // Ctrl+click adds a cursor; a plain click goes back to one\n    let (press_ctrl, press_plain) = ui.input(|i| {\n        let inside = i.pointer.interact_pos().map(|p| text_rect.contains(p)).unwrap_or(false);\n        (i.pointer.primary_pressed() && i.modifiers.command && inside, i.pointer.primary_pressed() && !i.modifiers.command && inside)\n    });\n    let primary_before = vs.cursor;\n", 1)
# after the cursor update, handle clicks
s = rep(s, "    let galley = &o.galley;\n    let gpos = o.galley_pos;",
        "    if press_ctrl {\n        if let Some((h, a)) = primary_before {\n            vs.extra.push(crate::multi::Sel { a, h });\n            vs.extra = crate::multi::normalize(vs.extra.clone());\n            vs.extra_hash = hash_text(text);\n        }\n    } else if press_plain {\n        vs.extra.clear();\n    }\n    let galley = &o.galley;\n    let gpos = o.galley_pos;")
# draw extra selections before the gutter
s = rep(s, "    painter.rect_filled(gutter_rect, 0.0, cfg.pal.bg);\n",
        '''    // extra cursors and selections
    for sel in &vs.extra {
        let (lo, hi) = (sel.lo(), sel.hi());
        let a = galley.pos_from_cursor(egui::text::CCursor::new(lo)).translate(gpos.to_vec2());
        if lo == hi {
            text_painter.vline(a.left(), a.y_range(), Stroke::new(2.0, cfg.pal.caret));
        } else {
            let b = galley.pos_from_cursor(egui::text::CCursor::new(hi)).translate(gpos.to_vec2());
            if (a.top() - b.top()).abs() < 1.0 {
                text_painter.rect_filled(Rect::from_min_max(Pos2::new(a.left(), a.top()), Pos2::new(b.left(), a.bottom())), 0.0, cfg.pal.selection);
            } else {
                // several rows: first row to its end, whole rows between, last row up to the end
                text_painter.rect_filled(Rect::from_min_max(Pos2::new(a.left(), a.top()), Pos2::new(text_rect.right(), a.bottom())), 0.0, cfg.pal.selection);
                if b.top() - a.bottom() > 1.0 {
                    text_painter.rect_filled(Rect::from_min_max(Pos2::new(text_rect.left(), a.bottom()), Pos2::new(text_rect.right(), b.top())), 0.0, cfg.pal.selection);
                }
                text_painter.rect_filled(Rect::from_min_max(Pos2::new(text_rect.left(), b.top()), Pos2::new(b.left(), b.bottom())), 0.0, cfg.pal.selection);
            }
            text_painter.vline(b.left(), b.y_range(), Stroke::new(2.0, cfg.pal.caret));
        }
    }
    painter.rect_filled(gutter_rect, 0.0, cfg.pal.bg);
''')
wr(p, s)

# ---------------------------------------------------------------- app.rs
p = 'src/app.rs'
s = rd(p)
s = rep(s, "mod menus;\n", "mod menus;\nmod multi_ops;\n")
s = rep(s, "    spell_dicts: Vec<(String, PathBuf, String)>,\n", "    spell_dicts: Vec<(String, PathBuf, String)>,\n    closed_files: Vec<PathBuf>,\n    focus_sidebar: bool,\n")
s = rep(s, "            spell_dicts: Vec::new(),\n", "            spell_dicts: Vec::new(),\n            closed_files: Vec::new(),\n            focus_sidebar: false,\n")
s = rep(s, "    Fonts,\n}", "    Fonts,\n    TextSearch,\n}")
s = rep(s, "                if !self.run_extra(other) {\n                    self.log(format!(\"Unknown command: {other}\"));",
        "                if !self.run_extra(other) && !self.run_multi(other) {\n                    self.log(format!(\"Unknown command: {other}\"));")
# remember closed files
s = rep(s, "            self.docs.remove(i);\n            if self.active >= self.docs.len() {",
        "            if let Some(p) = self.docs[i].path.clone() {\n                self.closed_files.retain(|x| *x != p);\n                self.closed_files.push(p);\n            }\n            self.docs.remove(i);\n            if self.active >= self.docs.len() {")
wr(p, s)

# ---------------------------------------------------------------- features.rs
p = 'src/app/features.rs'
s = rd(p)
s = rep(s, "    fn clipboard_set(&mut self, t: String) {", "    pub(super) fn clipboard_set(&mut self, t: String) {")
s = rep(s, "        if let Some(o) = f(&d.text, lo, hi) {\n            d.text = o.text;\n            d.view.select = Some(o.sel);\n        }",
        "        if let Some(o) = f(&d.text, lo, hi) {\n            d.text = o.text;\n            d.view.select = Some(o.sel);\n            d.view.extra.clear();\n        }")
s = rep(s, '            "single_selection" => {\n                let (lo, _) = self.sel();\n                self.select(lo, lo);\n            }',
        '            "single_selection" => {\n                let (lo, _) = self.sel();\n                if let Some(d) = self.docs.get_mut(self.active) {\n                    d.view.extra.clear();\n                }\n                self.select(lo, lo);\n            }')
s = rep(s, '            "quick_add_next" => self.quick_find(true),',
        '''            "quick_find_prev" => {
                let (lo, hi) = self.sel();
                if let Some(d) = self.docs.get(self.active) {
                    let c: Vec<char> = d.text.chars().collect();
                    let (a, b) = if lo == hi { textops::word_at(&c, lo) } else { (lo, hi) };
                    if a != b {
                        self.find.query = c[a..b].iter().collect();
                        self.find.whole = false;
                        let (case, regex) = (self.find.case, self.find.regex);
                        self.find.case = true;
                        self.find.regex = false;
                        self.find_step(false);
                        self.find.case = case;
                        self.find.regex = regex;
                    }
                }
            }
            "reopen_closed" => {
                if let Some(p) = self.closed_files.pop() {
                    self.open_path(&p);
                } else {
                    self.log("No closed files to reopen");
                }
            }
            "goto_words" => self.open_palette(PaletteMode::TextSearch),
            "focus_side_bar" => {
                self.s.show_sidebar = true;
                self.focus_sidebar = true;
            }
            "tab_last" => {
                if !self.docs.is_empty() {
                    self.active = self.docs.len() - 1;
                }
            }
            "toggle_case" => self.find.case = !self.find.case,
            "toggle_regex" => self.find.regex = !self.find.regex,
            "toggle_whole" => self.find.whole = !self.find.whole,
            "replace_all_panel" => self.replace_all(),''')
wr(p, s)

# ---------------------------------------------------------------- palette.rs : text search items
p = 'src/app/palette.rs'
s = rd(p)
s = rep(s, "            PaletteMode::Fonts => {", '''            PaletteMode::TextSearch => {
                // Goto Anything with "#": every non-empty line of the file
                let Some(d) = self.docs.get(self.active) else { return Vec::new() };
                let mut pos = 0usize;
                let mut v = Vec::new();
                for (n, l) in d.text.split('\\n').enumerate() {
                    if !l.trim().is_empty() {
                        v.push((l.trim().to_string(), format!("sym:{pos}"), format!("line {}", n + 1)));
                    }
                    pos += l.chars().count() + 1;
                }
                v
            }
            PaletteMode::Fonts => {''')
wr(p, s)

# ---------------------------------------------------------------- ui.rs
p = 'src/app/ui.rs'
s = rd(p)
s = rep(s, '                    PaletteMode::Fonts => "Choose the editor font…",', '                    PaletteMode::Fonts => "Choose the editor font…",\n                    PaletteMode::TextSearch => "Search text in this file…",')
s = rep(s, "                let resp = ui.add(egui::Button::selectable(sel, RichText::new(label).color(col)).frame_when_inactive(false));",
        "                let resp = ui.add(egui::Button::selectable(sel, RichText::new(label).color(col)).frame_when_inactive(false));\n                if self.focus_sidebar && i == self.active {\n                    resp.request_focus();\n                    self.focus_sidebar = false;\n                }")
wr(p, s)

# ---------------------------------------------------------------- keys.rs
p = 'src/app/keys.rs'
s = rd(p)
s = rep(s, '            (sc(c, Key::Num0), "font_reset"),', '            (sc(c, Key::Num0), "focus_side_bar"),')
s = rep(s, '            (sc(a, Key::C), "color_at_cursor"),', '            (sc(a, Key::C), "color_at_cursor"),\n            (sc(cs, Key::L), "split_lines"),\n            (sc(as_, Key::ArrowUp), "add_line_prev"),\n            (sc(as_, Key::ArrowDown), "add_line_next"),\n            (sc(Modifiers::COMMAND | Modifiers::ALT, Key::ArrowUp), "add_line_prev"),\n            (sc(Modifiers::COMMAND | Modifiers::ALT, Key::ArrowDown), "add_line_next"),\n            (sc(a, Key::F3), "find_all_under"),\n            (sc(a, Key::F2), "select_all_bookmarks"),\n            (sc(cs, Key::T), "reopen_closed"),\n            (sc(n, Key::F7), "build"),\n            (sc(c, Key::F4), "close"),\n            (sc(as_, Key::O), "switch_header"),\n            (sc(cs, Key::Backspace), "del_to_start"),\n            (sc(cs, Key::Delete), "del_to_end"),\n            (sc(c, Key::Semicolon), "goto_words"),\n            (sc(cs, Key::I), "find"),\n            (sc(cs, Key::F3), "quick_find_prev"),')
# Alt+0 is not a tab key in the original; Alt+9 = last tab
s = rep(s, "Key::Num7, Key::Num8, Key::Num9, Key::Num0];", "Key::Num7, Key::Num8];")
s = rep(s, "        if let Some(t) = tab_hit {\n            hits.push(format!(\"tab:{t}\"));\n        }",
        "        if let Some(t) = tab_hit {\n            hits.push(format!(\"tab:{t}\"));\n        }\n        if alt9 {\n            hits.push(\"tab_last\".into());\n        }")
s = rep(s, "        let mut tab_hit = None;", "        let mut tab_hit = None;\n        let mut alt9 = false;\n        let find_focus = self.find.open && !editor_focused && self.palette.is_none();")
s = rep(s, "            // Alt+1…Alt+0 (after the Alt+Shift layout keys, which must win)",
        "            if i.consume_shortcut(&sc(a, Key::Num9)) {\n                alt9 = true;\n            }\n            // find panel: Alt+C / R / W toggles, Alt+Enter finds all\n            if find_focus {\n                if i.consume_shortcut(&sc(Modifiers::COMMAND | Modifiers::ALT, Key::Enter)) {\n                    hits.push(\"replace_all_panel\".into());\n                }\n                if i.consume_shortcut(&sc(a, Key::Enter)) {\n                    hits.push(\"find_all\".into());\n                }\n                if i.consume_shortcut(&sc(a, Key::C)) {\n                    hits.push(\"toggle_case\".into());\n                }\n                if i.consume_shortcut(&sc(a, Key::R)) {\n                    hits.push(\"toggle_regex\".into());\n                }\n                if i.consume_shortcut(&sc(a, Key::W)) {\n                    hits.push(\"toggle_whole\".into());\n                }\n            }\n            // Alt+1…Alt+8 (after the Alt+Shift layout keys, which must win)")
# multi-cursor keys: handled before the single-cursor handlers
s = rep(s, "        // Auto-pair (auto_match_enabled): handled before the text box sees the characters",
        "        if editor_focused && self.has_multi() {\n            self.multi_keys(ctx);\n        }\n        // Auto-pair (auto_match_enabled): handled before the text box sees the characters")
wr(p, s)

# ---------------------------------------------------------------- menus.rs
p = 'src/app/menus.rs'
s = rep_src = rd(p)
s = rep(s, '                    for l in ["Sort", "Sort (Case Sensitive)", "Reverse", "Unique", "Shuffle"] {\n                        off(ui, l, "", MULTI);\n                    }',
        '                    for (l, k) in [("Sort", "sort"), ("Sort (Case Sensitive)", "sort_case"), ("Reverse", "reverse"), ("Unique", "unique"), ("Shuffle", "shuffle")] {\n                        item(ui, l, "", &format!("perm_sel:{k}"), &mut cmd);\n                    }')
s = rep(s, '                off(ui, "Split into Lines", "Ctrl+Shift+L", MULTI);', '                item(ui, "Split into Lines", "Ctrl+Shift+L", "split_lines", &mut cmd);')
s = rep(s, '                off(ui, "Add Previous Line", "Alt+Shift+Up", MULTI);\n                off(ui, "Add Next Line", "Alt+Shift+Down", MULTI);',
        '                item(ui, "Add Previous Line", "Alt+Shift+Up", "add_line_prev", &mut cmd);\n                item(ui, "Add Next Line", "Alt+Shift+Down", "add_line_next", &mut cmd);')
s = rep(s, '                off(ui, "Quick Find All", "Alt+F3", MULTI);', '                item(ui, "Quick Find All", "Alt+F3", "find_all_under", &mut cmd);')
s = rep(s, '                item(ui, "Quick Skip Next", "Ctrl+K, Ctrl+D", "quick_add_next", &mut cmd);', '                item(ui, "Quick Skip Next", "Ctrl+K, Ctrl+D", "quick_skip_next", &mut cmd);')
s = rep(s, '                    off(ui, "Select All Bookmarks", "Alt+F2", MULTI);', '                    item(ui, "Select All Bookmarks", "Alt+F2", "select_all_bookmarks", &mut cmd);')
s = rep(s, '                    item(ui, "Reset Size", "Ctrl+0", "font_reset", &mut cmd);', '                    item(ui, "Reset Size", "", "font_reset", &mut cmd);')
s = rep(s, '                    item(ui, "Reset Size", "", "font_reset", &mut cmd);', '                    item(ui, "Reset Size", "", "font_reset", &mut cmd);')
# Reopen Closed File at the top of Open Recent; Alt+0 removed from tab lists
s = rep(s, '                ui.menu_button("Open Recent", |ui| {\n                    if self.s.recent.is_empty() {', '                ui.menu_button("Open Recent", |ui| {\n                    item(ui, "Reopen Closed File", "Ctrl+Shift+T", "reopen_closed", &mut cmd);\n                    ui.separator();\n                    if self.s.recent.is_empty() {')
s = rep(s, '                        let sc = if n == 10 { "Alt+0".to_string() } else { format!("Alt+{n}") };\n                        item(ui, name, &sc, &format!("tab:{n}"), &mut cmd);',
        '                        let sc = if n <= 8 { format!("Alt+{n}") } else if n == 9 { String::new() } else { String::new() };\n                        item(ui, name, &sc, &format!("tab:{n}"), &mut cmd);')
s = rep(s, '                    for n in 1..=10 {\n                        let sc = if n == 10 { "Alt+0".to_string() } else { format!("Alt+{n}") };\n                        item(ui, &format!("Focus Selected Tab {n}"), &sc, &format!("tab:{n}"), &mut cmd);\n                    }', '                    ') if '"Focus Selected Tab' in s else s
wr(p, s)

# ---------------------------------------------------------------- key test table extras
p = 'tools/gen_keytests.py'
s = rd(p)
s = rep(s, 'extra = [("Ctrl+Shift+P", "palette_cmd")]', '''extra = [("Ctrl+Shift+P", "palette_cmd"),
         ("Ctrl+Alt+Up", "add_line_prev"), ("Ctrl+Alt+Down", "add_line_next"),
         ("Alt+Shift+Up", "add_line_prev"), ("Alt+Shift+Down", "add_line_next"),
         ("Ctrl+Shift+T", "reopen_closed"), ("F7", "build"), ("Ctrl+F4", "close"),
         ("Alt+Shift+O", "switch_header"), ("Ctrl+Shift+Backspace", "del_to_start"),
         ("Ctrl+Shift+Delete", "del_to_end"), ("Ctrl+;", "goto_words"),
         ("Ctrl+Shift+I", "find"), ("Ctrl+Shift+F3", "quick_find_prev"),
         ("Ctrl+0", "focus_side_bar"), ("Alt+9", "tab_last")]''')
s = rep(s, "for n in range(1, 11):\n    pairs.append((\"Alt+%d\" % (n % 10), \"tab:%d\" % n))", "for n in range(1, 9):\n    pairs.append((\"Alt+%d\" % n, \"tab:%d\" % n))")
wr(p, s)
print('patched12')
