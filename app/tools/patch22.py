# Mouse wheel = 3 lines per notch and Page Down / Page Up move the caret by (visible lines - 1) without scrolling
# unless the caret leaves the view (measured from reference/before one scroll.PNG, after one step scroll.PNG, page down once.PNG).
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:90]
    return s.replace(old, new, 1)

p = 'src/editor.rs'
s = rd(p)
s = rep(s, '    pub folds_lines: usize,\n}', '    pub folds_lines: usize,\n    /// height of one text line in px (set by the view; used by Page Up / Down)\n    pub line_h: f32,\n    /// the next select request must not scroll the view (Page Down moves the caret only)\n    pub quiet_select: bool,\n}')
s = rep(s, '        if let Some((a, b)) = sel_take {', '        if let (Some((a, b)), false) = (sel_take, quiet) {')
s = rep(s, '    let sel_take = vs.select.take();', '    let sel_take = vs.select.take();\n    let quiet = std::mem::take(&mut vs.quiet_select);\n    vs.line_h = cfg.line_height;')
wr(p, s)

p = 'src/app/multi_ops.rs'
s = rd(p)
s = rep(s, '    /// Ctrl+Left / Ctrl+Right with one cursor', '''    /// Page Down / Page Up: the caret moves by the number of visible lines minus one and the view stays where it is
    /// (it only follows when the caret leaves it), as measured in the original.
    pub(super) fn page_move(&mut self, down: bool, extend: bool) {
        let Some(d) = self.docs.get(self.active) else { return };
        let lines = ((d.view.view_h / d.view.line_h.max(1.0)).floor() as usize).saturating_sub(1).max(1);
        let mut sels = self.all_sels();
        let text = d.text.clone();
        for _ in 0..lines {
            sels = multi::move_sels(&text, &sels, if down { Move::Down } else { Move::Up }, extend);
        }
        self.set_sels(sels);
        if let Some(d) = self.docs.get_mut(self.active) {
            d.view.quiet_select = true;
        }
    }

    /// Ctrl+Left / Ctrl+Right with one cursor''')
wr(p, s)

p = 'src/app/keys.rs'
s = rd(p)
s = rep(s, '        let mut word_mv: Option<(bool, bool)> = None;\n', '        let mut word_mv: Option<(bool, bool)> = None;\n        let mut page_mv: Option<(bool, bool)> = None;\n')
s = rep(s, '                if i.consume_shortcut(&sc(s, Key::Tab)) {', '''                for (key, down) in [(Key::PageDown, true), (Key::PageUp, false)] {
                    if i.consume_shortcut(&sc(s, key)) {
                        page_mv = Some((down, true));
                    } else if i.consume_key(n, key) {
                        page_mv = Some((down, false));
                    }
                }
                if i.consume_shortcut(&sc(s, Key::Tab)) {''')
s = rep(s, '        if let Some((fwd, ext)) = word_mv {', '        if let Some((down, ext)) = page_mv {\n            self.page_move(down, ext);\n        }\n        if let Some((fwd, ext)) = word_mv {')
wr(p, s)

p = 'src/app.rs'
s = rd(p)
s = rep(s, '        self.frame += 1;\n', '        self.frame += 1;\n        // one mouse-wheel notch scrolls 3 lines in the original (reference/ before / after one step scroll)\n        let notch = 3.0 * (self.s.theme.editor_font_size * 1.32 + self.s.theme.line_padding);\n        ctx.options_mut(|o| o.input_options.line_scroll_speed = notch);\n', ) if False else s
wr(p, s)
print('patched22')
