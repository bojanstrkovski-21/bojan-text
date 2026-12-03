# Folder tree of the side bar like the original's (attachments/picture-2.png): 20 px rows, grey #64676a triangle and
# folder icon, label #ccc 31 px right of the triangle, 12 px indent per level, selected row hsl(215,10%,25%).
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/app/ui.rs'
s = rd(p)
s = rep(s, '    fn tree(&mut self, ui: &mut egui::Ui, dir: &Path, name: &str, depth: usize, open: &mut Option<PathBuf>) {\n        let p = self.pal;\n        let expanded = depth == 0 || self.expanded.contains(dir);\n',
'''    fn tree(&mut self, ui: &mut egui::Ui, dir: &Path, name: &str, depth: usize, open: &mut Option<PathBuf>) {
        let p = self.pal;
        let expanded = depth == 0 || self.expanded.contains(dir);
        if self.s.theme.sublime_chrome && p.dark {
            let ufs = self.s.theme.ui_font_size;
            let resp = tree_row(ui, egui::Id::new(("tree_dir", dir)), depth, name, if expanded { 2 } else { 1 }, false, ufs);
            if resp.clicked() && depth > 0 {
                if expanded {
                    self.expanded.remove(dir);
                } else {
                    self.expanded.insert(dir.to_path_buf());
                }
            }
            if !expanded {
                return;
            }
            let entries = self.dir_cache.entry(dir.to_path_buf()).or_insert_with(|| read_dir_sorted(dir)).clone();
            for (path, is_dir) in entries {
                let n = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                if is_dir {
                    self.tree(ui, &path, &n, depth + 1, open);
                } else {
                    let active = self.docs.get(self.active).and_then(|d| d.path.as_ref()) == Some(&path);
                    if tree_row(ui, egui::Id::new(("tree_file", &path)), depth + 1, &n, 0, active, ufs).clicked() {
                        *open = Some(path.clone());
                    }
                }
            }
            return;
        }
''')
s = rep(s, 'impl App {\n', '''/// One row of the folder tree (kind: 0 file, 1 closed folder, 2 open folder), drawn edge to edge like the original's.
fn tree_row(ui: &mut egui::Ui, id: egui::Id, depth: usize, name: &str, kind: u8, active: bool, ufs: f32) -> egui::Response {
    let (lay, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 20.0), egui::Sense::hover());
    let rect = egui::Rect::from_min_max(egui::pos2(lay.left() - 10.0, lay.top()), egui::pos2(lay.right() + 6.0, lay.bottom()));
    let resp = ui.interact(rect, id, egui::Sense::click());
    if active {
        ui.painter().rect_filled(rect, 0.0, theme::hsl(215.0, 0.10, 0.25));
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, theme::hsl(215.0, 0.10, 0.19));
    }
    let cy = rect.center().y;
    let x0 = rect.left() + 21.0 + depth as f32 * 12.0;
    let grey = Color32::from_rgb(0x64, 0x67, 0x6a);
    if kind > 0 {
        let pts = if kind == 2 {
            vec![egui::pos2(x0 - 3.5, cy - 2.0), egui::pos2(x0 + 3.5, cy - 2.0), egui::pos2(x0, cy + 3.0)]
        } else {
            vec![egui::pos2(x0 - 2.0, cy - 3.5), egui::pos2(x0 + 3.0, cy), egui::pos2(x0 - 2.0, cy + 3.5)]
        };
        ui.painter().add(egui::Shape::convex_polygon(pts, grey, egui::Stroke::NONE));
        // folder icon: 15 x 11 px with a small tab (measured in attachments/picture-2.png)
        ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(x0 + 9.0, cy - 5.0), egui::pos2(x0 + 24.0, cy + 5.0)), 1.0, grey);
        ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(x0 + 9.0, cy - 7.0), egui::pos2(x0 + 14.0, cy - 5.0)), 1.0, grey);
        if kind == 2 {
            ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(x0 + 11.0, cy - 3.0), egui::pos2(x0 + 22.0, cy + 3.0)), 0.0, theme::hsl(215.0, 0.10, 0.15));
        }
    }
    let col = if active { Color32::from_gray(0xe6) } else { Color32::from_gray(0xcc) };
    ui.painter().with_clip_rect(rect).text(egui::pos2(x0 + 31.0, cy), egui::Align2::LEFT_CENTER, name, FontId::proportional(ufs), col);
    resp
}

impl App {
    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {''')
wr(p, s)
print('patched20')
