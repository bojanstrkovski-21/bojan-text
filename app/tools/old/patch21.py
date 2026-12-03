# Code folding, the side bar's scroll bars and the window title like the original's.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:90]
    return s.replace(old, new, 1)

# ------------------------------------------------------------------ textops: foldable regions
p = 'src/textops.rs'
s = rd(p)
s += '''
/// Foldable regions by indentation: (first line, last line, 0) for every line that is followed by more deeply
/// indented lines (blank lines are ignored). Lines are counted from 0.
pub fn fold_regions(text: &str, tab: usize) -> Vec<(usize, usize, usize)> {
    let lines: Vec<&str> = text.split('\\n').collect();
    if lines.len() > 100_000 {
        return Vec::new();
    }
    let ind: Vec<Option<usize>> = lines
        .iter()
        .map(|l| {
            if l.trim().is_empty() {
                None
            } else {
                let mut c = 0usize;
                for ch in l.chars() {
                    match ch {
                        ' ' => c += 1,
                        '\\t' => c += tab - c % tab,
                        _ => break,
                    }
                }
                Some(c)
            }
        })
        .collect();
    let mut out = Vec::new();
    for i in 0..lines.len() {
        let Some(ii) = ind[i] else { continue };
        let mut last = None;
        let mut j = i + 1;
        while j < lines.len() {
            match ind[j] {
                None => {}
                Some(x) if x > ii => last = Some(j),
                Some(_) => break,
            }
            j += 1;
        }
        if let Some(l) = last {
            out.push((i, l, 0));
        }
    }
    out
}

/// The same regions with their nesting depth (1 = not inside another region).
pub fn fold_depths(regs: &[(usize, usize, usize)]) -> Vec<(usize, usize, usize)> {
    let mut stack: Vec<usize> = Vec::new();
    let mut out = Vec::with_capacity(regs.len());
    for &(h, l, _) in regs {
        while stack.last().map(|&e| e < h).unwrap_or(false) {
            stack.pop();
        }
        out.push((h, l, stack.len() + 1));
        stack.push(l);
    }
    out
}

#[cfg(test)]
mod fold_tests {
    use super::*;

    #[test]
    fn regions_and_depths() {
        let t = "fn a() {\\n    if x {\\n        y();\\n    }\\n}\\n\\nfn b() {\\n    z();\\n}\\n";
        let r = fold_regions(t, 4);
        assert_eq!(r, vec![(0, 3, 0), (1, 2, 0), (6, 7, 0)]);
        let d = fold_depths(&r);
        assert_eq!(d.iter().map(|x| x.2).collect::<Vec<_>>(), vec![1, 2, 1]);
    }
}
'''
wr(p, s)

# ------------------------------------------------------------------ editor.rs
p = 'src/editor.rs'
s = rd(p)
s = rep(s, '    pub modified: Option<(usize, usize)>,\n}', '    pub modified: Option<(usize, usize)>,\n    /// gutter buttons that fold / unfold (the setting fold_buttons)\n    pub fold_buttons: bool,\n}')
s = rep(s, '    pub extra_hash: u64,\n}', '    pub extra_hash: u64,\n    /// folded regions: (first line, last line); the lines after the first are hidden\n    pub folds: Vec<(usize, usize)>,\n    /// number of lines the folds belong to (they are dropped when it changes)\n    pub folds_lines: usize,\n}')
s = rep(s, 'fn build_job(text: &str, cfg: &ViewCfg, hl: &HlCache, colors: &[ColorMatch], finds: &[(usize, usize)], wrap_width: f32) -> LayoutJob {',
        '''/// Byte ranges of the folded (hidden) lines: every line after a fold's first line, with its line break.
fn hidden_ranges(text: &str, folds: &[(usize, usize)]) -> Vec<(usize, usize)> {
    if folds.is_empty() {
        return Vec::new();
    }
    let starts: Vec<usize> = std::iter::once(0).chain(text.match_indices('\\n').map(|(i, _)| i + 1)).collect();
    let mut v: Vec<(usize, usize)> = Vec::new();
    for &(h, l) in folds {
        let (Some(&a), b) = (starts.get(h + 1), starts.get(l + 1).copied().unwrap_or(text.len())) else { continue };
        if a < b {
            v.push((a, b));
        }
    }
    v.sort_unstable();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (a, b) in v {
        match out.last_mut() {
            Some(last) if a <= last.1 => last.1 = last.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn build_job(text: &str, cfg: &ViewCfg, hl: &HlCache, colors: &[ColorMatch], finds: &[(usize, usize)], hidden: &[(usize, usize)], wrap_width: f32) -> LayoutJob {''')
s = rep(s, '    for r in cfg.spell {\n        cuts.push(r.0);\n        cuts.push(r.1);\n    }\n    cuts.sort_unstable();',
        '    for r in cfg.spell {\n        cuts.push(r.0);\n        cuts.push(r.1);\n    }\n    for h in hidden {\n        cuts.push(h.0);\n        cuts.push(h.1);\n    }\n    cuts.sort_unstable();')
s = rep(s, '    let fmt_for = |a: usize, mut f: TextFormat| -> TextFormat {\n',
        '''    let fmt_for = |a: usize, mut f: TextFormat| -> TextFormat {
        // folded lines: no height, no ink
        let hi = hidden.partition_point(|h| h.0 <= a);
        if hi > 0 && a < hidden[hi - 1].1 {
            f.font_id = FontId::monospace(1.0);
            f.color = Color32::TRANSPARENT;
            f.background = Color32::TRANSPARENT;
            f.line_height = Some(0.5);
            f.underline = Stroke::NONE;
            return f;
        }
''')
s = rep(s, '        let job = build_job(t, cfg, &vs.hl, &vs.colors.list, &finds, ww);', '        let job = build_job(t, cfg, &vs.hl, &vs.colors.list, &finds, &hidden, ww);')
# prepare hidden before the layouter closure
s = rep(s, '    let finds_q = cfg.find.map(|(q, c, r)| (q.to_string(), c, r));',
        '''    // folds belong to the lines they were made on
    let n_lines = text.matches('\\n').count() + 1;
    if vs.folds_lines != n_lines {
        vs.folds.clear();
        vs.folds_lines = n_lines;
    }
    let hidden = hidden_ranges(text, &vs.folds);
    let finds_q = cfg.find.map(|(q, c, r)| (q.to_string(), c, r));''')
# cursor inside folded lines unfolds them
s = rep(s, '    if let Some(r) = o.cursor_range {\n        vs.cursor = Some((r.primary.index.0, r.secondary.index.0));\n    }',
        '''    if let Some(r) = o.cursor_range {
        vs.cursor = Some((r.primary.index.0, r.secondary.index.0));
    }
    if !vs.folds.is_empty() {
        if let Some((h, _)) = vs.cursor {
            let cl = text[..char_to_byte(text, h)].matches('\\n').count();
            vs.folds.retain(|&(a, l)| !(cl > a && cl <= l));
        }
    }''')
# row loop: hidden rows, markers
s = rep(s, '    let colors = &vs.colors.list;\n    let mut color_i = 0usize;',
        '''    let colors = &vs.colors.list;
    let regions: Vec<(usize, usize, usize)> = if cfg.fold_buttons && text.len() < 2_000_000 { crate::textops::fold_regions(text, cfg.tab_size.max(1)) } else { Vec::new() };
    let gutter_hovered = ui.input(|i| i.pointer.hover_pos()).map(|p| gutter_rect.contains(p)).unwrap_or(false);
    let mut toggle_fold: Option<usize> = None;
    let mut color_i = 0usize;''')
s = rep(s, '        let visible = row_top + row_h >= clip.top() && row_top <= clip.bottom();\n',
        '        let visible = row_top + row_h >= clip.top() && row_top <= clip.bottom() && row_h >= 2.0;\n')
s = rep(s, '                // indent guides (original: indent_guide_options = draw_normal)\n',
        '''                // folding: "…" after a folded line, triangle in the gutter
                let folded = vs.folds.iter().any(|&(a, _)| a == l0);
                if folded {
                    let end_c = egui::text::CCursor::new(row_char_start + row_chars);
                    let pe = galley.pos_from_cursor(end_c).translate(gpos.to_vec2());
                    let mr = Rect::from_min_size(Pos2::new(pe.left() + 6.0, row_top + (row_h - 14.0) / 2.0), egui::vec2(24.0, 14.0));
                    text_painter.rect_filled(mr, 3.0, mix(cfg.pal.bg, cfg.pal.fg, 0.2));
                    text_painter.text(mr.center(), egui::Align2::CENTER_CENTER, "…", cfg.font.clone(), mix(cfg.pal.bg, cfg.pal.fg, 0.7));
                    if ui.interact(mr, id.with(("fold_marker", l0)), Sense::click()).clicked() {
                        toggle_fold = Some(l0);
                    }
                }
                if cfg.fold_buttons && (folded || (gutter_hovered && regions.iter().any(|r| r.0 == l0))) {
                    let c = Pos2::new(gutter_rect.right() - 9.0, row_top + row_h / 2.0);
                    let pts = if folded {
                        vec![Pos2::new(c.x - 2.5, c.y - 4.0), Pos2::new(c.x + 3.0, c.y), Pos2::new(c.x - 2.5, c.y + 4.0)]
                    } else {
                        vec![Pos2::new(c.x - 4.0, c.y - 2.5), Pos2::new(c.x + 4.0, c.y - 2.5), Pos2::new(c.x, c.y + 3.0)]
                    };
                    painter.add(Shape::convex_polygon(pts, mix(cfg.pal.bg, cfg.pal.fg, 0.5), Stroke::NONE));
                    if ui.interact(Rect::from_center_size(c, egui::vec2(14.0, row_h)), id.with(("fold_button", l0)), Sense::click()).clicked() {
                        toggle_fold = Some(l0);
                    }
                }
                // indent guides (original: indent_guide_options = draw_normal)
''')
s = rep(s, '    // diagnostics squiggles and gutter markers\n',
        '''    if let Some(l0) = toggle_fold {
        if let Some(pos) = vs.folds.iter().position(|&(a, _)| a == l0) {
            vs.folds.remove(pos);
        } else if let Some(&(h, l, _)) = regions.iter().find(|r| r.0 == l0) {
            vs.folds.push((h, l));
            // keep the cursor out of the lines that just disappeared
            if let Some((hc, _)) = vs.cursor {
                let cl = text_now[..char_to_byte(text_now, hc)].matches('\\n').count();
                if cl > h && cl <= l {
                    let mut start = 0usize;
                    for (n, ln) in text_now.split('\\n').enumerate() {
                        if n == h {
                            let c = byte_to_char(text_now, start + ln.len());
                            vs.select = Some((c, c));
                            break;
                        }
                        start += ln.len() + 1;
                    }
                }
            }
        }
    }

    // diagnostics squiggles and gutter markers
''')
wr(p, s)

# ------------------------------------------------------------------ theme.rs: scroll bar look
p = 'src/theme.rs'
s = rd(p)
s += '''
/// Scroll bars like the original's: 7 px wide, square, solid (side bar track #373b3e, handle #5f6264; text view handle #535353).
pub fn scroll_look(ui: &mut egui::Ui, track: Color32, thumb: Color32) {
    let sp = &mut ui.style_mut().spacing.scroll;
    *sp = egui::style::ScrollStyle::solid();
    sp.bar_width = 7.0;
    sp.bar_inner_margin = 0.0;
    sp.bar_outer_margin = 0.0;
    sp.handle_min_length = 20.0;
    let v = ui.visuals_mut();
    v.extreme_bg_color = track;
    v.widgets.inactive.bg_fill = thumb;
    v.widgets.hovered.bg_fill = mix(thumb, Color32::WHITE, 0.15);
    v.widgets.active.bg_fill = mix(thumb, Color32::WHITE, 0.3);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.corner_radius = CornerRadius::ZERO;
    }
}
'''
wr(p, s)

# ------------------------------------------------------------------ ui.rs: side bar scroll bars, ViewCfg
p = 'src/app/ui.rs'
s = rd(p)
s = rep(s, '        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {\n            ui.add_space(10.0);',
        '        if chrome {\n            theme::scroll_look(ui, Color32::from_rgb(0x37, 0x3b, 0x3e), Color32::from_rgb(0x5f, 0x62, 0x64));\n        }\n        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {\n            ui.add_space(10.0);')
s = rep(s, '            sublime_chrome: self.s.theme.sublime_chrome && self.pal.dark,\n', '            sublime_chrome: self.s.theme.sublime_chrome && self.pal.dark,\n            fold_buttons: self.s.fold_buttons,\n')
wr(p, s)

p = 'src/editor.rs'
s = rd(p)
s = rep(s, '    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));\n',
        '    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));\n    if cfg.sublime_chrome {\n        crate::theme::scroll_look(&mut child, cfg.pal.bg, Color32::from_gray(0x53));\n    }\n')
wr(p, s)

# ------------------------------------------------------------------ app.rs: settings, mod, run chain, title
p = 'src/app.rs'
s = rd(p)
s = rep(s, 'mod soft;\n', 'mod folding;\nmod soft;\n')
s = rep(s, '    pub sidebar_width: f32,\n', '    pub sidebar_width: f32,\n    /// fold buttons in the gutter (the original\'s setting fold_buttons, default on)\n    pub fold_buttons: bool,\n')
s = rep(s, '            sidebar_width: 157.0,\n', '            sidebar_width: 157.0,\n            fold_buttons: true,\n')
s = rep(s, 'if !self.run_extra(other) && !self.run_multi(other) {', 'if !self.run_extra(other) && !self.run_multi(other) && !self.run_fold(other) {')
s = rep(s, '''                    let path = d.path.as_ref().map(|p| p.display().to_string()).unwrap_or(d.title.clone());
                    format!("{}{} - {}", path, if d.dirty() { " •" } else { "" }, APP_NAME)''',
        '''                    // like Sublime: "file • (folder) - Sublime Text"
                    let path = d.path.as_ref().map(|p| p.display().to_string()).unwrap_or(d.title.clone());
                    let folder = self.all_folders().first().and_then(|f| f.file_name().map(|n| n.to_string_lossy().to_string()));
                    format!("{}{}{} - {}", path, if d.dirty() { " •" } else { "" }, folder.map(|f| format!(" ({f})")).unwrap_or_default(), APP_NAME)''')
wr(p, s)

# ------------------------------------------------------------------ userprefs: fold_buttons
p = 'src/app/userprefs.rs'
s = rd(p)
s = rep(s, '        if let Some(b) = flag(&m, "word_wrap") {', '        if let Some(b) = flag(&m, "fold_buttons") {\n            self.s.fold_buttons = b;\n        }\n        if let Some(b) = flag(&m, "word_wrap") {')
wr(p, s)

# ------------------------------------------------------------------ menus: real folding items
p = 'src/app/menus.rs'
s = rd(p)
a = s.index('                    let why = "Folding isn\'t supported by this editor\'s text view yet";')
b = s.index('                ui.menu_button("Convert Case"')
s = s[:a] + '''                    let can_fold = self.has_foldable();
                    let can_unfold = self.has_folds();
                    let why = "Nothing to fold here";
                    if can_fold { item(ui, "Fold", "Ctrl+Shift+[", "fold", &mut cmd) } else { off(ui, "Fold", "Ctrl+Shift+[", why) }
                    if can_unfold { item(ui, "Unfold", "Ctrl+Shift+]", "unfold", &mut cmd) } else { off(ui, "Unfold", "Ctrl+Shift+]", "No folded lines") }
                    if can_unfold { item(ui, "Unfold All", "Ctrl+K, Ctrl+J", "unfold_all", &mut cmd) } else { off(ui, "Unfold All", "Ctrl+K, Ctrl+J", "No folded lines") }
                    ui.separator();
                    if can_fold { item(ui, "Fold All", "Ctrl+K, Ctrl+1", "fold_level:1", &mut cmd) } else { off(ui, "Fold All", "Ctrl+K, Ctrl+1", why) }
                    for n in 2..=9 {
                        let sc = format!("Ctrl+K, Ctrl+{n}");
                        if can_fold { item(ui, &format!("Fold Level {n}"), &sc, &format!("fold_level:{n}"), &mut cmd) } else { off(ui, &format!("Fold Level {n}"), &sc, why) }
                    }
                    ui.separator();
                    off(ui, "Fold Tag Attributes", "Ctrl+K, Ctrl+T", "Not built yet");
                });
''' + s[b:]
wr(p, s)

# ------------------------------------------------------------------ keys: folding keys run the commands
p = 'src/app/keys.rs'
s = rd(p)
for n in range(1, 10):
    s = rep(s, '(c, Key::Num%d, "na:Code folding"),' % n, '(c, Key::Num%d, "fold_level:%d"),' % (n, n))
s = rep(s, '(c, Key::Num0, "na:Code folding"),', '(c, Key::Num0, "unfold_all"),')
s = rep(s, '(c, Key::J, "na:Code folding"),', '(c, Key::J, "unfold_all"),')
s = rep(s, '(sc(cs, Key::OpenBracket), "na:Code folding"),', '(sc(cs, Key::OpenBracket), "fold"),')
s = rep(s, '(sc(cs, Key::CloseBracket), "na:Code folding"),', '(sc(cs, Key::CloseBracket), "unfold"),')
wr(p, s)

p = 'tools/gen_keytests.py'
s = rd(p)
s = rep(s, "'fold': 'na:Code folding', 'unfold': 'na:Code folding',\n    'fold_by_level': 'na:Code folding', 'unfold_all': 'na:Code folding', 'fold_tag_attributes': 'na:Code folding',",
        "'fold': 'fold', 'unfold': 'unfold',\n    'unfold_all': 'unfold_all', 'fold_tag_attributes': 'na:Code folding',")
s = rep(s, "    if cmd == 'toggle_bookmark':", "    if cmd == 'fold_by_level':\n        return 'fold_level:%s' % re.search(r'\"level\": (\\d)', a).group(1)\n    if cmd == 'toggle_bookmark':")
wr(p, s)
print('patched21')
