# Side bar and minimap measured from the person's picture (attachments/picture-1.png, 100 % scale):
# side bar 157 px wide, #22262a, "OPEN FILES" heading bold #e6e6e6, rows 20 px, selected row #393f46,
# label #ccc / selected #e6e6e6 at 29 px, close "x" (or green dot #3bbe80 when unsaved) at 20 px;
# minimap 96 px wide, its box #2e2e2e.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/theme.rs'
s = rd(p)
s = rep(s, 'fn hsl(h: f32, s: f32, l: f32) -> Color32 {', 'pub fn hsl(h: f32, s: f32, l: f32) -> Color32 {')
wr(p, s)

p = 'src/editor.rs'
s = rd(p)
s = rep(s, 'if cfg.minimap && full.width() > 400.0 { 110.0 } else { 0.0 }', 'if cfg.minimap && full.width() > 400.0 { 96.0 } else { 0.0 }')
s = rep(s, 'Color32::from_rgba_unmultiplied(0x44, 0x44, 0x44, 0x60));\n    }',
        'if cfg.sublime_chrome { cfg.pal.line_hl } else { Color32::from_rgba_unmultiplied(0x44, 0x44, 0x44, 0x60) });\n    }')
wr(p, s)

p = 'src/app.rs'
s = rd(p)
s = rep(s, '.default_size(220.0)', '.default_size(157.0)')
wr(p, s)

p = 'src/app/ui.rs'
s = rd(p)
s = rep(s, '''        let head = |t: &str| RichText::new(t).size(hs).strong().color(mix(p.fg, p.sidebar_bg, 0.45));''',
        '''        let chrome = self.s.theme.sublime_chrome && p.dark;
        let head = |t: &str| {
            if chrome {
                RichText::new(t).size(13.0).strong().color(Color32::from_gray(0xe6))
            } else {
                RichText::new(t).size(hs).strong().color(mix(p.fg, p.sidebar_bg, 0.45))
            }
        };''')
s = rep(s, '''                let sel = i == self.active;
                let label = format!("{}{}", if d.dirty() { "● " } else { "" }, d.title);''',
        '''                let sel = i == self.active;
                if chrome {
                    // the original's OPEN FILES row: 20 px, selected row hsl(215,10%,25%), close x or green dot at 20 px
                    let (rect, resp) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::click());
                    if sel {
                        ui.painter().rect_filled(rect, 0.0, theme::hsl(215.0, 0.10, 0.25));
                    } else if resp.hovered() {
                        ui.painter().rect_filled(rect, 0.0, theme::hsl(215.0, 0.10, 0.19));
                    }
                    let cy = rect.center().y;
                    let cb = egui::Rect::from_center_size(egui::pos2(rect.left() + 20.0, cy), egui::vec2(14.0, 16.0));
                    let cresp = ui.interact(cb, egui::Id::new(("side_close", d.id)), egui::Sense::click());
                    if d.dirty() && !cresp.hovered() {
                        ui.painter().circle_filled(cb.center(), 3.0, Color32::from_rgb(0x3b, 0xbe, 0x80));
                    } else {
                        ui.painter().text(cb.center(), egui::Align2::CENTER_CENTER, "×", FontId::proportional(13.0), Color32::from_gray(if cresp.hovered() { 0xe6 } else { 0x80 }));
                    }
                    let col = if sel { Color32::from_gray(0xe6) } else { Color32::from_gray(0xcc) };
                    ui.painter().with_clip_rect(rect).text(egui::pos2(rect.left() + 29.0, cy), egui::Align2::LEFT_CENTER, &d.title, FontId::proportional(self.s.theme.ui_font_size), col);
                    if self.focus_sidebar && i == self.active {
                        resp.request_focus();
                        self.focus_sidebar = false;
                    }
                    if cresp.clicked() || resp.middle_clicked() {
                        close = Some(i);
                    } else if resp.clicked() {
                        activate = Some(i);
                    }
                    continue;
                }
                let label = format!("{}{}", if d.dirty() { "● " } else { "" }, d.title);''')
wr(p, s)
print('patched19')
