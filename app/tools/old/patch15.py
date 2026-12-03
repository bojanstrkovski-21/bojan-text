# Look of the original's chrome (measured from reference/ pictures of the person's Sublime Text):
# menu bar 22 px #2b2b2b, tab bar 32 px #414141, status bar 22 px #2e3238 (= hsl(215,10%,20%), Default Dark
# "ui_bg"), menu popups #2b2b2b with #414141 hovered rows, side bar hsl(215,10%,15%).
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
s = rep(s, "    pub tinted_surfaces: bool,\n}", "    pub tinted_surfaces: bool,\n    /// the original's own chrome colours and sizes (Default Dark theme) instead of colours derived from the scheme\n    #[serde(default = \"yes\")]\n    pub sublime_chrome: bool,\n}\n\nfn yes() -> bool {\n    true\n}")
s = rep(s, "            tinted_surfaces: true,\n        }", "            tinted_surfaces: true,\n            sublime_chrome: true,\n        }")
s = rep(s, "    pub widget_bg: Color32,\n    pub code_bg: Color32,\n}", "    pub widget_bg: Color32,\n    pub code_bg: Color32,\n    /// menu bar and menu pop-ups\n    pub menu_bg: Color32,\n    /// hovered menu row / selected menu title\n    pub hover_bg: Color32,\n}\n\n/// hsl(h, s, l) with s and l in 0..1\nfn hsl(h: f32, s: f32, l: f32) -> Color32 {\n    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;\n    let hp = h / 60.0;\n    let x = c * (1.0 - (hp % 2.0 - 1.0).abs());\n    let (r, g, b) = match hp as u32 {\n        0 => (c, x, 0.0),\n        1 => (x, c, 0.0),\n        2 => (0.0, c, x),\n        3 => (0.0, x, c),\n        4 => (x, 0.0, c),\n        _ => (c, 0.0, x),\n    };\n    let m = l - c / 2.0;\n    let q = |v: f32| ((v + m) * 255.0).round() as u8;\n    Color32::from_rgb(q(r), q(g), q(b))\n}")
# palette construction: wrap into let pal then override
s = rep(s, "    Palette {\n        dark,\n        bg,", "    let mut pal = Palette {\n        dark,\n        bg,")
s = rep(s, "        code_bg: if dark { mix(bg, Color32::BLACK, 0.25) } else { mix(bg, Color32::from_rgb(20, 30, 50), 0.05) },\n    }\n}",
        "        code_bg: if dark { mix(bg, Color32::BLACK, 0.25) } else { mix(bg, Color32::from_rgb(20, 30, 50), 0.05) },\n        menu_bg: mix(sidebar_bg, bg, 0.5),\n        hover_bg: mix(if dark { mix(sidebar_bg, Color32::WHITE, 0.06) } else { mix(sidebar_bg, Color32::WHITE, 0.6) }, accent, 0.18),\n    };\n    if o.sublime_chrome && dark {\n        // measured in the person's Sublime Text (reference/): bar colours are the scheme background with a white tint\n        pal.menu_bg = mix(bg, Color32::WHITE, 0.105);\n        pal.tabbar_bg = mix(bg, Color32::WHITE, 0.2);\n        pal.hover_bg = pal.tabbar_bg;\n        pal.tab_inactive = pal.tabbar_bg;\n        pal.tab_hover = mix(pal.tabbar_bg, Color32::WHITE, 0.06);\n        pal.status_bg = hsl(215.0, 0.10, 0.20); // Default Dark ui_bg\n        pal.sidebar_bg = hsl(215.0, 0.10, 0.15); // Default Dark sidebar_bg\n        pal.border = pal.menu_bg;\n    }\n    pal\n}")
s = rep(s, "    v.window_fill = mix(p.sidebar_bg, p.bg, 0.5);", "    v.window_fill = p.menu_bg;")
s = rep(s, "    w.hovered.weak_bg_fill = mix(p.widget_bg, p.accent, 0.18);", "    w.hovered.weak_bg_fill = p.hover_bg;")
wr(p, s)

p = 'src/app.rs'
s = rd(p)
s = rep(s, 'egui::Panel::top("menubar").frame(egui::Frame::new().fill(p.status_bg).inner_margin(egui::Margin::symmetric(6, 3)))',
        'egui::Panel::top("menubar").exact_size(22.0).frame(egui::Frame::new().fill(p.menu_bg).inner_margin(egui::Margin::symmetric(6, 0)))')
s = rep(s, 'egui::Panel::bottom("status").exact_size(26.0)', 'egui::Panel::bottom("status").exact_size(22.0)')
wr(p, s)

p = 'src/app/ui.rs'
s = rd(p)
s = rep(s, 'ui.allocate_exact_size(egui::vec2(w, 35.0), egui::Sense::click());', 'ui.allocate_exact_size(egui::vec2(w, 32.0), egui::Sense::click());')
s = rep(s, 'egui::Panel::top(("pane_tabs", g)).exact_size(35.0)', 'egui::Panel::top(("pane_tabs", g)).exact_size(32.0)')
s = rep(s, 'let r = rect.with_min_y(rect.top() + 5.0);', 'let r = rect.with_min_y(rect.top() + if style == TabStyle::Square { 0.0 } else { 3.0 });')
wr(p, s)
print('patched15')
