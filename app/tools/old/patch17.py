# Menus drawn like the original's (measured from reference/02-edit-*.png etc.): 22 px rows, text 34 px from the
# left edge, shortcut 20 px from the right edge, square pop-ups, grey separator lines, #414141 hovered row.
import io
import re

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/app/menus.rs'
s = rd(p)
a = s.index('fn item(ui: &mut egui::Ui')
b = s.index('const MULTI')
new_helpers = '''/// Look of a pop-up menu in the original: 22 px rows, text 34 px from the left, shortcuts 20 px from the right.
fn menu_look(ui: &mut egui::Ui) {
    let sp = ui.spacing_mut();
    sp.button_padding = egui::vec2(34.0, 0.0);
    sp.item_spacing = egui::vec2(0.0, 0.0);
    sp.interact_size.y = 22.0;
    ui.visuals_mut().widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, Color32::from_gray(128));
    ui.visuals_mut().widgets.hovered.corner_radius = egui::CornerRadius::ZERO;
    ui.visuals_mut().widgets.active.corner_radius = egui::CornerRadius::ZERO;
    ui.visuals_mut().widgets.open.corner_radius = egui::CornerRadius::ZERO;
}

/// One menu row: label, optional shortcut, optional check mark. Greyed when not enabled.
fn row(ui: &mut egui::Ui, label: &str, sc: &str, enabled: bool, checked: bool) -> egui::Response {
    let font = egui::TextStyle::Button.resolve(ui.style());
    let strong = ui.visuals().text_color();
    let col = if enabled { strong } else { ui.visuals().weak_text_color() };
    let lg = ui.painter().layout_no_wrap(label.to_string(), font.clone(), col);
    let sg = ui.painter().layout_no_wrap(sc.to_string(), font, ui.visuals().weak_text_color());
    let want = 34.0 + lg.size().x + if sc.is_empty() { 0.0 } else { 40.0 + sg.size().x } + 20.0;
    ui.set_min_width(want);
    let w = ui.available_width().max(want);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 22.0), if enabled { egui::Sense::click() } else { egui::Sense::hover() });
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, ui.visuals().widgets.hovered.weak_bg_fill);
    }
    let cy = rect.center().y;
    if checked {
        let cg = ui.painter().layout_no_wrap("✔".to_string(), egui::TextStyle::Button.resolve(ui.style()), col);
        ui.painter().galley(egui::pos2(rect.left() + 10.0, cy - cg.size().y / 2.0), cg, col);
    }
    ui.painter().galley(egui::pos2(rect.left() + 34.0, cy - lg.size().y / 2.0), lg, col);
    if !sc.is_empty() {
        ui.painter().galley(egui::pos2(rect.right() - 20.0 - sg.size().x, cy - sg.size().y / 2.0), sg, col);
    }
    resp
}

fn item(ui: &mut egui::Ui, label: &str, sc: &str, id: &str, cmd: &mut Cmd) {
    if row(ui, label, sc, true, false).clicked() {
        *cmd = Some(id.to_string());
        ui.close();
    }
}

/// An item this version can't do yet: shown greyed with the reason on hover.
fn off(ui: &mut egui::Ui, label: &str, sc: &str, why: &str) {
    row(ui, label, sc, false, false).on_hover_text(why);
}

fn check(ui: &mut egui::Ui, label: &str, sc: &str, on: bool, id: &str, cmd: &mut Cmd) {
    if row(ui, label, sc, true, on).clicked() {
        *cmd = Some(id.to_string());
        ui.close();
    }
}

'''
s = s[:a] + new_helpers + s[b:]
# every pop-up menu gets the look
s, n = re.subn(r'(ui\.menu_button\([^\n]*\|ui\| \{)\n', lambda m: m.group(1) + '\n menu_look(ui);\n', s)
print('menu closures patched:', n)
wr(p, s)

p = 'src/theme.rs'
s = rd(p)
s = rep(s, "    style.spacing.interact_size.y = 20.0 * d;", "    style.spacing.interact_size.y = 20.0 * d;\n    if o.sublime_chrome {\n        // pop-up menus of the original: square, flush rows, no shadow\n        style.spacing.menu_margin = egui::Margin { left: 0, right: 0, top: 2, bottom: 2 };\n        style.spacing.menu_spacing = 0.0;\n        style.visuals.menu_corner_radius = CornerRadius::ZERO;\n        style.visuals.popup_shadow = egui::epaint::Shadow::NONE;\n    }")
wr(p, s)

p = 'src/app.rs'
s = rd(p)
wr(p, s)
print('patched17')
