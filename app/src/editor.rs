//! The text view: syntax-colored TextEdit with gutter, current line, indent
//! guides, color-code decorations, find highlights, diagnostics and minimap.

use crate::colors::{find_colors, ColorMatch};
use crate::highlight::HlCache;
use crate::lsp::Diag;
use crate::theme::{mix, Palette};
use eframe::egui::{self, text::LayoutJob, Color32, FontId, Pos2, Rect, Sense, Shape, Stroke, TextFormat};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use syntect::highlighting::{FontStyle, Theme};
use syntect::parsing::{SyntaxReference, SyntaxSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorStyle {
    Fill,
    Underline,
    Outline,
}

#[derive(Default)]
pub struct ColorCache {
    pub hash: u64,
    pub named: bool,
    pub list: Vec<ColorMatch>,
}

impl ColorCache {
    pub fn update(&mut self, text: &str, hash: u64, named: bool) {
        if self.hash != hash || self.named != named || (hash == 0 && !text.is_empty()) {
            self.list = find_colors(text, named);
            self.hash = hash;
            self.named = named;
        }
    }
    pub fn at(&self, byte: usize) -> Option<&ColorMatch> {
        let i = self.list.partition_point(|c| c.start <= byte);
        if i == 0 {
            return None;
        }
        let c = &self.list[i - 1];
        (byte < c.end).then_some(c)
    }
}

fn is_bracket(c: char, angle: bool) -> bool {
    matches!(c, '(' | ')' | '[' | ']' | '{' | '}' | '<' | '>') && (angle || !matches!(c, '<' | '>'))
}

/// The matching bracket for the character at the caret. Tags (`<` / `>`) are included when `tags` is set.
fn bracket_pair(text: &str, cursor: usize, angle: bool, tags: bool) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return None;
    }
    let i = cursor.min(chars.len());
    let at = if i < chars.len() && is_bracket(chars[i], angle || tags) {
        i
    } else if i > 0 && is_bracket(chars[i - 1], angle || tags) {
        i - 1
    } else {
        return None;
    };
    let open = chars[at];
    let (pair, forward) = match open {
        '(' => (')', true),
        ')' => ('(', false),
        '[' => (']', true),
        ']' => ('[', false),
        '{' => ('}', true),
        '}' => ('{', false),
        '<' => ('>', true),
        '>' => ('<', false),
        _ => return None,
    };
    let mut depth = 0i32;
    if forward {
        for j in at..chars.len() {
            if chars[j] == open {
                depth += 1;
            } else if chars[j] == pair {
                depth -= 1;
                if depth == 0 {
                    return Some((at, j));
                }
            }
        }
    } else {
        for j in (0..=at).rev() {
            if chars[j] == open {
                depth += 1;
            } else if chars[j] == pair {
                depth -= 1;
                if depth == 0 {
                    return Some((j, at));
                }
            }
        }
    }
    None
}

pub fn hash_text(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

pub struct ViewCfg<'a> {
    pub ss: &'a SyntaxSet,
    pub syntax: &'a SyntaxReference,
    pub theme: &'a Theme,
    pub hl_key: String,
    pub pal: &'a Palette,
    /// draw the gutter details of the original (box behind the current line number)
    pub sublime_chrome: bool,
    pub font: FontId,
    pub line_height: f32,
    pub wrap: bool,
    pub colorizer: bool,
    pub color_style: ColorStyle,
    pub named_colors: bool,
    pub gutter_swatches: bool,
    /// (query, match case, regex)
    pub find: Option<(&'a str, bool, bool)>,
    pub highlight_line: bool,
    pub line_numbers: bool,
    pub minimap: bool,
    pub tab_size: usize,
    pub diags: Option<&'a Vec<Diag>>,
    /// vertical guide columns (View ▸ Ruler)
    pub rulers: &'a [usize],
    /// misspelled words (byte ranges) to underline
    pub spell: &'a [(usize, usize)],
    /// wrap at this column when word wrap is on (0 = window width)
    pub wrap_column: usize,
    /// bookmarked line numbers (0-based)
    pub bookmarks: &'a [usize],
    /// lines changed since the last save: [start, end) (start == end marks deleted lines)
    pub modified: Option<(usize, usize)>,
    /// old text of that change, shown beside it when Toggle Diff Hunk is on (empty = hidden)
    pub diff_old: &'a str,
    /// gutter buttons that fold / unfold (the setting fold_buttons)
    pub fold_buttons: bool,
    /// "none", "selection" or "all"
    pub draw_white_space: &'a str,
    pub indent_guides: bool,
    pub match_brackets: bool,
    pub match_angle: bool,
    pub match_tags: bool,
    pub scroll_speed: f32,
    pub block_caret: bool,
    pub menu_md: bool,
    pub menu_path: bool,
    pub menu_dirty: bool,
}

#[derive(Default)]
pub struct ViewState {
    pub hl: HlCache,
    pub colors: ColorCache,
    pub cursor: Option<(usize, usize)>, // char range (primary, secondary)
    pub select: Option<(usize, usize)>, // request: select char range and scroll to it
    pub scroll_y: f32,
    pub content_h: f32,
    pub view_h: f32,
    pub set_scroll: Option<f32>,
    pub focus: bool,
    /// offset of the pointer inside the minimap viewport box while dragging it
    pub mm_grab: Option<f32>,
    /// further selections besides the text box's own cursor (multiple cursors)
    pub extra: Vec<crate::multi::Sel>,
    /// hash of the text the extra selections belong to (they are dropped when it changes)
    pub extra_hash: u64,
    /// column selection (middle button, or Shift + right button): where the drag started
    pub col_anchor: Option<Pos2>,
    pub scroll_x: f32,
    /// a mouse selection started inside the text and the button is still down
    pub sel_drag: bool,
    /// text drag and drop: the selected chars being dragged
    pub drag_text: Option<(usize, usize)>,
    /// folded regions: (first line, last line); the lines after the first are hidden
    pub folds: Vec<(usize, usize)>,
    /// number of lines the folds belong to (they are dropped when it changes)
    pub folds_lines: usize,
    /// height of one text line in px (set by the view; used by Page Up / Down)
    pub line_h: f32,
    /// the next select request must not scroll the view (Page Down moves the caret only)
    pub quiet_select: bool,
    /// where the animated mouse-wheel scroll is heading (y offset)
    pub wheel_target: Option<f32>,
    /// tag attributes folded to "…": byte ranges [start, end) of the hidden text
    pub attr_folds: Vec<(usize, usize)>,
    /// hash of the text those ranges belong to
    pub attr_hash: u64,
    /// Edit ▸ Text ▸ Toggle Diff Hunk
    pub inline_diff: bool,
}

#[derive(Default)]
pub struct ViewOutput {
    pub changed: bool,
    pub color_edit: Option<ColorMatch>,
    pub hover_char: Option<usize>,
    pub galley_rows: usize,
    /// screen position of the caret (bottom-left), for the word-suggestion list
    pub caret_pos: Option<Pos2>,
    /// command chosen in the right-click menu
    pub menu: Option<&'static str>,
}

/// Byte ranges of the folded (hidden) lines: every line after a fold's first line, with its line break.
fn hidden_ranges(text: &str, folds: &[(usize, usize)]) -> Vec<(usize, usize)> {
    if folds.is_empty() {
        return Vec::new();
    }
    let starts: Vec<usize> = std::iter::once(0).chain(text.match_indices('\n').map(|(i, _)| i + 1)).collect();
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

fn build_job(text: &str, cfg: &ViewCfg, hl: &HlCache, colors: &[ColorMatch], finds: &[(usize, usize)], hidden: &[(usize, usize)], wrap_width: f32) -> LayoutJob {
    let mut job = LayoutJob { text: text.to_string(), ..Default::default() };
    job.wrap.max_width = if cfg.wrap { wrap_width } else { f32::INFINITY };
    let base = TextFormat {
        font_id: cfg.font.clone(),
        color: cfg.pal.fg,
        line_height: Some(cfg.line_height),
        ..Default::default()
    };
    if text.is_empty() {
        // an empty file still needs one full-height row (egui takes an empty row's height from the first section)
        job.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: egui::text::ByteIndex(0)..egui::text::ByteIndex(0), format: base });
        return job;
    }
    // boundaries of overlays
    let mut cuts: Vec<usize> = Vec::new();
    if cfg.colorizer {
        for c in colors {
            cuts.push(c.start);
            cuts.push(c.end);
        }
    }
    for f in finds {
        cuts.push(f.0);
        cuts.push(f.1);
    }
    for r in cfg.spell {
        cuts.push(r.0);
        cuts.push(r.1);
    }
    for h in hidden {
        cuts.push(h.0);
        cuts.push(h.1);
    }
    cuts.sort_unstable();
    cuts.dedup();

    let fmt_for = |a: usize, mut f: TextFormat| -> TextFormat {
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
        if cfg.colorizer {
            let i = colors.partition_point(|c| c.start <= a);
            if i > 0 && a < colors[i - 1].end {
                let col = colors[i - 1].color;
                match cfg.color_style {
                    ColorStyle::Fill => {
                        // paint over the editor background so translucent colors still read well
                        let solid = crate::theme::mix(cfg.pal.bg, Color32::from_rgb((col.r * 255.0) as u8, (col.g * 255.0) as u8, (col.b * 255.0) as u8), col.a);
                        f.background = solid;
                        f.color = if crate::theme::luminance(solid) > 0.55 { Color32::from_rgb(16, 18, 24) } else { Color32::WHITE };
                    }
                    ColorStyle::Underline => {
                        f.underline = Stroke::new(3.0, col.to_color32());
                    }
                    ColorStyle::Outline => {}
                }
            }
        }
        let sp = cfg.spell.partition_point(|m| m.0 <= a);
        if sp > 0 && a < cfg.spell[sp - 1].1 {
            f.underline = Stroke::new(1.5, Color32::from_rgb(0xf0, 0x5d, 0x5d));
        }
        let j = finds.partition_point(|m| m.0 <= a);
        if j > 0 && a < finds[j - 1].1 {
            f.background = cfg.pal.find_hl;
        }
        f
    };

    let push = |job: &mut LayoutJob, a: usize, b: usize, f: TextFormat| {
        if a >= b {
            return;
        }
        // split at overlay boundaries
        let mut s = a;
        let mut k = cuts.partition_point(|&c| c <= a);
        while s < b {
            let e = if k < cuts.len() && cuts[k] < b { cuts[k] } else { b };
            job.sections.push(egui::text::LayoutSection { leading_space: 0.0, byte_range: egui::text::ByteIndex(s)..egui::text::ByteIndex(e), format: fmt_for(s, f.clone()) });
            s = e;
            k += 1;
        }
    };

    let in_sync = hl.spans.len() == hl.line_starts.len() && !hl.spans.is_empty();
    if !in_sync || text.is_empty() {
        push(&mut job, 0, text.len(), base.clone());
        return job;
    }
    let mut covered = 0;
    for (i, spans) in hl.spans.iter().enumerate() {
        let ls = hl.line_starts[i];
        if spans.is_empty() {
            let end = hl.line_starts.get(i + 1).copied().unwrap_or(text.len());
            push(&mut job, ls, end.min(text.len()), base.clone());
            covered = end.min(text.len());
            continue;
        }
        for (s, e, st) in spans {
            let a = (ls + s).min(text.len());
            let b = (ls + e).min(text.len());
            let mut f = base.clone();
            f.color = Color32::from_rgba_unmultiplied(st.foreground.r, st.foreground.g, st.foreground.b, st.foreground.a);
            f.italics = st.font_style.contains(FontStyle::ITALIC);
            if st.font_style.contains(FontStyle::UNDERLINE) {
                f.underline = Stroke::new(1.0, f.color);
            }
            push(&mut job, a, b, f);
            covered = b;
        }
    }
    if covered < text.len() {
        push(&mut job, covered, text.len(), base);
    }
    job
}

pub fn find_matches(text: &str, q: &str, case: bool, regex: bool) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    if q.is_empty() {
        return out;
    }
    if regex {
        let pat = if case { q.to_string() } else { format!("(?i){q}") };
        if let Ok(re) = fancy_regex::Regex::new(&pat) {
            for m in re.find_iter(text).flatten() {
                if m.end() > m.start() {
                    out.push((m.start(), m.end()));
                }
                if out.len() > 20000 {
                    break;
                }
            }
        }
        return out;
    }
    if case {
        let mut i = 0;
        while let Some(p) = text[i..].find(q) {
            out.push((i + p, i + p + q.len()));
            i += p + q.len().max(1);
            if out.len() > 20000 {
                break;
            }
        }
    } else {
        let t = text.to_ascii_lowercase();
        let ql = q.to_ascii_lowercase();
        let mut i = 0;
        while let Some(p) = t[i..].find(&ql) {
            out.push((i + p, i + p + ql.len()));
            i += p + ql.len().max(1);
            if out.len() > 20000 {
                break;
            }
        }
    }
    out
}

pub fn char_to_byte(text: &str, ch: usize) -> usize {
    text.char_indices().nth(ch).map(|(b, _)| b).unwrap_or(text.len())
}
pub fn byte_to_char(text: &str, b: usize) -> usize {
    text[..b.min(text.len())].chars().count()
}

/// Show the editor for one document inside `rect`.
pub fn editor_view(ui: &mut egui::Ui, id: egui::Id, text: &mut String, vs: &mut ViewState, cfg: &ViewCfg) -> ViewOutput {
    let mut out = ViewOutput::default();
    let full = ui.available_rect_before_wrap();
    ui.painter().rect_filled(full, 0.0, cfg.pal.bg);
    let char_w = ui.ctx().fonts_mut(|f| f.glyph_width(&cfg.font, '0'));
    let line_count = text.bytes().filter(|&b| b == b'\n').count() + 1;
    let digits = (line_count.max(1) as f32).log10().floor() as usize + 1;
    let gutter_w = if cfg.line_numbers { (digits.max(if cfg.sublime_chrome { 1 } else { 2 }) as f32) * char_w + 36.0 } else { 18.0 };
    // the minimap is hidden in narrow panes so the text keeps its room
    let mm_w = if cfg.minimap && full.width() > 400.0 { 96.0 } else { 0.0 };
    let gutter_rect = Rect::from_min_max(full.min, Pos2::new(full.left() + gutter_w, full.bottom()));
    let mm_rect = Rect::from_min_max(Pos2::new(full.right() - mm_w, full.top()), full.max);
    let text_rect = Rect::from_min_max(Pos2::new(gutter_rect.right(), full.top()), Pos2::new(mm_rect.left(), full.bottom()));

    // apply a requested selection before the widget runs
    let te_id = id.with("te");
    if !vs.extra.is_empty() && vs.extra_hash != hash_text(text) {
        vs.extra.clear();
    }
    // Ctrl+click adds a cursor; a plain click goes back to one
    let (press_ctrl, press_plain) = ui.input(|i| {
        let inside = i.pointer.interact_pos().map(|p| text_rect.contains(p)).unwrap_or(false);
        (i.pointer.primary_pressed() && i.modifiers.command && inside, i.pointer.primary_pressed() && !i.modifiers.command && inside)
    });
    let primary_before = vs.cursor;
    if let Some((a, b)) = vs.select.take() {
        let mut st = egui::TextEdit::load_state(ui.ctx(), te_id).unwrap_or_default();
        st.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(a), egui::text::CCursor::new(b))));
        egui::TextEdit::store_state(ui.ctx(), te_id, st);
        ui.memory_mut(|m| m.request_focus(te_id));
        vs.focus = true;
        vs.cursor = Some((b, a));
        vs.select = Some((a, b)); // keep for scroll after layout
    }
    if vs.focus {
        ui.memory_mut(|m| m.request_focus(te_id));
        vs.focus = false;
    }

    // folds belong to the lines they were made on
    let n_lines = text.matches('\n').count() + 1;
    if vs.folds_lines != n_lines {
        // keep the folds that the edit did not touch: those above it stay, those below move with the lines
        if !vs.folds.is_empty() && vs.folds_lines > 0 {
            let delta = n_lines as isize - vs.folds_lines as isize;
            let cur_char = vs.cursor.map(|c| c.0).unwrap_or(0);
            let cl = text[..char_to_byte(text, cur_char)].matches('\n').count() as isize;
            let e = if delta > 0 { cl - delta } else { cl };
            let old = std::mem::take(&mut vs.folds);
            vs.folds = old
                .into_iter()
                .filter_map(|(h, l)| {
                    let (hi, li) = (h as isize, l as isize);
                    if li < e {
                        Some((h, l))
                    } else if hi > e && hi + delta >= 0 {
                        Some(((hi + delta) as usize, (li + delta) as usize))
                    } else {
                        None
                    }
                })
                .collect();
        } else {
            vs.folds.clear();
        }
        vs.folds_lines = n_lines;
    }
    let text_hash = hash_text(text);
    if vs.attr_hash != text_hash {
        vs.attr_folds.clear();
        vs.attr_hash = 0;
    }
    let mut hidden = hidden_ranges(text, &vs.folds);
    if !vs.attr_folds.is_empty() {
        hidden.extend(vs.attr_folds.iter().copied());
        hidden.sort_unstable();
        let mut merged: Vec<(usize, usize)> = Vec::new();
        for (a, b) in hidden {
            match merged.last_mut() {
                Some(last) if a <= last.1 => last.1 = last.1.max(b),
                _ => merged.push((a, b)),
            }
        }
        hidden = merged;
    }
    let finds_q = cfg.find.map(|(q, c, r)| (q.to_string(), c, r));
    let col_wrap = if cfg.wrap && cfg.wrap_column > 0 { Some(cfg.wrap_column as f32 * char_w + 12.0) } else { None };
    let mut layouter = |ui: &egui::Ui, buf: &dyn egui::TextBuffer, wrap_width: f32| -> Arc<egui::Galley> {
        let t = buf.as_str();
        vs.hl.update(t, cfg.syntax, cfg.ss, cfg.theme, &cfg.hl_key);
        if cfg.colorizer || cfg.gutter_swatches {
            vs.colors.update(t, hash_text(t), cfg.named_colors);
        }
        let finds = finds_q.as_ref().map(|(q, c, r)| find_matches(t, q, *c, *r)).unwrap_or_default();
        let ww = col_wrap.map(|w| w.min(wrap_width)).unwrap_or(wrap_width);
        let job = build_job(t, cfg, &vs.hl, &vs.colors.list, &finds, &hidden, ww);
        ui.ctx().fonts_mut(|f| f.layout_job(job))
    };

    let mut sa = egui::ScrollArea::both().id_salt(id.with("scroll")).auto_shrink([false, false]);
    if cfg.wrap {
        sa = egui::ScrollArea::vertical().id_salt(id.with("scroll")).auto_shrink([false, false]);
    }
    sa = sa.animated(false);
    if let Some(y) = vs.set_scroll.take() {
        vs.wheel_target = None;
        sa = sa.vertical_scroll_offset(y.max(0.0));
    }
    // Mouse wheel (line units): 3 lines per notch. The original eases to the new position within about 0.15 s
    // (picture-4.gif: 20 % of the distance in the first 100 ms frame, all of it in the next).
    // The wheel events are taken in the app's raw-input hook; here they become a scroll target.
    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("editor_text_rect"), text_rect));
    {
        let notches = ui.ctx().data_mut(|d| d.remove_temp::<f32>(egui::Id::new("wheel_pending"))).unwrap_or(0.0);
        let max = (vs.content_h - vs.view_h).max(0.0);
        if notches != 0.0 {
            let from = vs.wheel_target.unwrap_or(vs.scroll_y);
            let lines = 3.0 * cfg.scroll_speed.max(0.1);
            vs.wheel_target = Some((from - notches * lines * cfg.line_height).clamp(0.0, max));
        }
        if let Some(t) = vs.wheel_target {
            let dt = ui.ctx().input(|i| i.stable_dt).min(0.1);
            let k = 1.0 - (-dt / 0.04).exp();
            let next = vs.scroll_y + (t - vs.scroll_y) * k;
            if (t - next).abs() < 0.5 {
                vs.wheel_target = None;
                sa = sa.vertical_scroll_offset(t);
            } else {
                sa = sa.vertical_scroll_offset(next);
                ui.ctx().request_repaint();
            }
        }
    }
    // dragging a selection past the left or right edge keeps scrolling sideways, so the selection can go on
    if press_plain {
        vs.sel_drag = true;
    }
    if !ui.input(|i| i.pointer.primary_down()) {
        vs.sel_drag = false;
    }
    if vs.sel_drag && !cfg.wrap {
        if let Some(p) = ui.input(|i| i.pointer.latest_pos()) {
            let over = if p.x > text_rect.right() { p.x - text_rect.right() } else if p.x < text_rect.left() { p.x - text_rect.left() } else { 0.0 };
            if over != 0.0 {
                sa = sa.horizontal_scroll_offset((vs.scroll_x + over.clamp(-120.0, 120.0) * 0.5).max(0.0));
                ui.ctx().request_repaint();
            }
        }
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(text_rect));
    if cfg.sublime_chrome {
        crate::theme::scroll_look(&mut child, cfg.pal.bg, Color32::from_gray(0x53));
    }
    let view_rows = (text_rect.height() / cfg.line_height).ceil() as usize;
    let sel_take = vs.select.take();
    let quiet = std::mem::take(&mut vs.quiet_select);
    vs.line_h = cfg.line_height;
    let scroll_out = sa.show(&mut child, |ui| {
        let bg_idx = ui.painter().add(Shape::Noop);
        if cfg.block_caret {
            ui.visuals_mut().text_cursor.stroke.width = (cfg.font.size * 0.55).max(6.0);
        }
        let te = egui::TextEdit::multiline(text)
            .id(te_id)
            .font(cfg.font.clone())
            .frame(egui::Frame::NONE)
            .margin(egui::Margin { left: 4, right: 8, top: 0, bottom: 0 })
            .desired_width(if cfg.wrap { text_rect.width() - 16.0 } else { f32::INFINITY })
            .desired_rows(view_rows.max(1))
            .lock_focus(true)
            .text_color(cfg.pal.fg)
            .layouter(&mut layouter);
        let o = te.show(ui);
        // scroll past end (original: scroll_past_end = true)
        ui.allocate_space(egui::vec2(1.0, (text_rect.height() - cfg.line_height * 3.0).max(0.0)));
        if let Some((a, b)) = sel_take {
            let r = o.galley.pos_from_cursor(egui::text::CCursor::new(b.max(a))).translate(o.galley_pos.to_vec2());
            if quiet {
                // Page Up / Down: the view stays put unless the caret would leave it (then it moves just enough)
                ui.scroll_to_rect(r, None);
            } else {
                ui.scroll_to_rect(r.expand(cfg.line_height * 2.0), Some(egui::Align::Center));
            }
        }
        (o, bg_idx)
    });
    let (o, bg_idx) = scroll_out.inner;
    vs.scroll_y = scroll_out.state.clamped_offset().y;
    vs.scroll_x = scroll_out.state.clamped_offset().x;
    vs.content_h = scroll_out.content_size.y;
    vs.view_h = scroll_out.inner_rect.height();
    out.changed = o.response.changed();
    o.response.context_menu(|ui| {
        crate::app::menus::menu_look(ui);
        let mut pick = |ui: &mut egui::Ui, label: &str, sc: &str, id: &'static str, on: bool| {
            if crate::app::menus::row(ui, label, sc, on, false).clicked() && on {
                out.menu = Some(id);
                ui.close();
            }
        };
        if cfg.menu_md {
            pick(ui, "Paste as Markdown", "", "paste_md", true);
            ui.separator();
        }
        pick(ui, "Show Unsaved Changes…", "", "show_unsaved", cfg.menu_dirty);
        ui.separator();
        pick(ui, "Cut", "Ctrl+X", "cut", true);
        pick(ui, "Copy", "Ctrl+C", "copy", true);
        pick(ui, "Paste", "Ctrl+V", "paste", true);
        ui.separator();
        pick(ui, "Select All", "Ctrl+A", "select_all", true);
        ui.separator();
        pick(ui, "Open Containing Folder…", "", "open_containing", cfg.menu_path);
        pick(ui, "Open Terminal Here…", "", "open_terminal", cfg.menu_path);
        pick(ui, "Copy File Path", "", "copy_path", cfg.menu_path);
        pick(ui, "Reveal in Side Bar", "", "reveal_sidebar", cfg.menu_path);
        ui.separator();
        pick(ui, "Insert color with color picker", "Ctrl+Shift+C", "insert_color", true);
        pick(ui, "Goto Definition", "F12", "goto_def", true);
        if cfg.menu_md {
            ui.separator();
            pick(ui, "Fold Section", "Ctrl+Shift+[", "fold", true);
            pick(ui, "Unfold Section", "Ctrl+Shift+]", "unfold", true);
        } else {
            ui.separator();
            pick(ui, "Fold", "Ctrl+Shift+[", "fold", true);
            pick(ui, "Unfold", "Ctrl+Shift+]", "unfold", true);
        }
        ui.separator();
        pick(ui, "Open as Hexadecimal", "", "reopen_hex", cfg.menu_path);
    });
    out.galley_rows = o.galley.rows.len();
    if let Some(r) = o.cursor_range {
        vs.cursor = Some((r.primary.index.0, r.secondary.index.0));
    }
    if !vs.folds.is_empty() {
        if let Some((h, _)) = vs.cursor {
            let cl = text[..char_to_byte(text, h)].matches('\n').count();
            vs.folds.retain(|&(a, l)| !(cl > a && cl <= l));
        }
    }
    // a right click inside the selected text keeps the selection (so Cut / Copy in the menu still work);
    // a right click elsewhere moves the caret there, as usual
    {
        let (rpress, rpos) = ui.input(|i| (i.pointer.button_pressed(egui::PointerButton::Secondary) && !i.modifiers.shift, i.pointer.interact_pos()));
        if rpress {
            if let (Some((h, a)), Some(pp)) = (primary_before, rpos) {
                let (lo, hi) = (a.min(h), a.max(h));
                if lo < hi && text_rect.contains(pp) {
                    let idx = o.galley.cursor_from_pos(pp - o.galley_pos).index.0;
                    if idx >= lo && idx <= hi {
                        vs.select = Some((a, h));
                        vs.quiet_select = true;
                    }
                }
            }
        }
    }
    if press_ctrl {
        if let Some((h, a)) = primary_before {
            vs.extra.push(crate::multi::Sel { a, h });
            vs.extra = crate::multi::normalize(vs.extra.clone());
            vs.extra_hash = hash_text(text);
        }
    } else if press_plain {
        vs.extra.clear();
    }
    let galley = &o.galley;
    let gpos = o.galley_pos;
    // drag and drop of selected text (hold Ctrl to copy)
    {
        let (ptr, released, ctrl) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_released(), i.modifiers.command));
        if press_plain && !press_ctrl {
            vs.drag_text = None;
            if let (Some((h, a)), Some(p)) = (primary_before, ptr) {
                let (lo, hi) = (a.min(h), a.max(h));
                let idx = galley.cursor_from_pos(p - gpos).index.0;
                if lo < hi && idx > lo && idx < hi {
                    vs.drag_text = Some((lo, hi));
                }
            }
        }
        if let Some((lo, hi)) = vs.drag_text {
            if released {
                vs.drag_text = None;
                if let Some(p) = ptr.filter(|p| text_rect.contains(*p)) {
                    let idx = galley.cursor_from_pos(p - gpos).index.0;
                    if idx <= lo || idx >= hi {
                        let chars: Vec<char> = text.chars().collect();
                        let piece: String = chars[lo..hi.min(chars.len())].iter().collect();
                        let n = piece.chars().count();
                        let mut rest: Vec<char> = chars.clone();
                        let mut at = idx.min(chars.len());
                        if !ctrl {
                            rest.drain(lo..lo + n);
                            if at > lo {
                                at -= n;
                            }
                        }
                        let mut out_s: String = rest[..at].iter().collect();
                        if at == rest.len() && at > 0 && rest[at - 1] != '\n' && piece.contains('\n') {
                            out_s.push('\n');
                        }
                        out_s.push_str(&piece);
                        out_s.extend(rest[at..].iter());
                        *text = out_s;
                        vs.select = Some((at, at + n));
                        out.changed = true;
                    } else {
                        vs.select = Some((idx, idx));
                    }
                } else {
                    vs.select = Some((lo, hi));
                }
            } else {
                // keep the selection while dragging instead of letting the drag reselect
                vs.select = Some((lo, hi));
                vs.quiet_select = true;
            }
        }
    }
    // column selection: one selection per text row between the drag's start and the pointer
    {
        use egui::PointerButton::{Middle, Secondary};
        let (pressed, down, ptr) = ui.input(|i| {
            let sh = i.modifiers.shift;
            (i.pointer.button_pressed(Middle) || (sh && i.pointer.button_pressed(Secondary)), i.pointer.button_down(Middle) || (sh && i.pointer.button_down(Secondary)), i.pointer.interact_pos())
        });
        if pressed && ptr.map(|p| text_rect.contains(p)).unwrap_or(false) {
            vs.col_anchor = ptr.map(|p| (p - gpos).to_pos2());
        }
        if !down {
            vs.col_anchor = None;
        }
        if let (Some(a), true, Some(p)) = (vs.col_anchor, down, ptr.map(|p| (p - gpos).to_pos2())) {
            // positions are relative to the text, so the selection stays right while the view scrolls
            let (y0, y1) = (a.y.min(p.y), a.y.max(p.y));
            let (x0, x1) = (a.x.min(p.x), a.x.max(p.x));
            let mut sels: Vec<(usize, usize)> = Vec::new();
            for row in &galley.rows {
                let (top, bottom) = (row.min_y(), row.max_y());
                if bottom < y0 || top > y1 {
                    continue;
                }
                let ry = row.rect().center().y;
                let lo = galley.cursor_from_pos(egui::vec2(x0, ry)).index.0;
                let hi = galley.cursor_from_pos(egui::vec2(x1, ry)).index.0;
                // wrapped rows of one line would give two selections at the same spot: keep it simple
                sels.push(if a.x <= p.x { (lo, hi) } else { (hi, lo) });
            }
            if let Some((pa, ph)) = sels.pop() {
                vs.select = Some((pa, ph));
                vs.quiet_select = true;
                vs.extra = sels.into_iter().map(|(a, h)| crate::multi::Sel { a, h }).collect();
                vs.extra = crate::multi::normalize(vs.extra.clone());
                vs.extra_hash = hash_text(text);
                ui.ctx().request_repaint();
            }
        }
    }
    out.caret_pos = vs.cursor.map(|(p, _)| galley.pos_from_cursor(egui::text::CCursor::new(p)).translate(gpos.to_vec2()).left_bottom());
    let painter = ui.painter().with_clip_rect(full);
    let text_painter = ui.painter().with_clip_rect(text_rect);
    let clip = text_rect;

    // current line highlight + gutter
    let cursor_char = vs.cursor.map(|c| c.0).unwrap_or(0);
    let cur_rect = galley.pos_from_cursor(egui::text::CCursor::new(cursor_char)).translate(gpos.to_vec2());
    // Everything that goes behind the text: the current line, then the extra selections. (The extra
    // selections used to be painted over the text, which hid it until the selection was gone.)
    let mut behind: Vec<Shape> = Vec::new();
    if cfg.highlight_line {
        let r = Rect::from_min_max(Pos2::new(text_rect.left(), cur_rect.top()), Pos2::new(text_rect.right(), cur_rect.bottom()));
        behind.push(Shape::rect_filled(r, 0.0, cfg.pal.line_hl));
    }
    // extra cursors and selections
    for sel in &vs.extra {
        let (lo, hi) = (sel.lo(), sel.hi());
        let a = galley.pos_from_cursor(egui::text::CCursor::new(lo)).translate(gpos.to_vec2());
        if lo == hi {
            text_painter.vline(a.left(), a.y_range(), Stroke::new(2.0, cfg.pal.caret));
        } else {
            let b = galley.pos_from_cursor(egui::text::CCursor::new(hi)).translate(gpos.to_vec2());
            if (a.top() - b.top()).abs() < 1.0 {
                behind.push(Shape::rect_filled(Rect::from_min_max(Pos2::new(a.left(), a.top()), Pos2::new(b.left(), a.bottom())), 0.0, cfg.pal.selection));
            } else {
                // several rows: first row to its end, whole rows between, last row up to the end
                behind.push(Shape::rect_filled(Rect::from_min_max(Pos2::new(a.left(), a.top()), Pos2::new(text_rect.right(), a.bottom())), 0.0, cfg.pal.selection));
                if b.top() - a.bottom() > 1.0 {
                    behind.push(Shape::rect_filled(Rect::from_min_max(Pos2::new(text_rect.left(), a.bottom()), Pos2::new(text_rect.right(), b.top())), 0.0, cfg.pal.selection));
                }
                behind.push(Shape::rect_filled(Rect::from_min_max(Pos2::new(text_rect.left(), b.top()), Pos2::new(b.left(), b.bottom())), 0.0, cfg.pal.selection));
            }
            text_painter.vline(b.left(), b.y_range(), Stroke::new(2.0, cfg.pal.caret));
        }
    }
    if cfg.match_brackets {
        if let Some((a, b)) = bracket_pair(text, cursor_char, cfg.match_angle, cfg.match_tags) {
            for at in [a, b] {
                let ra = galley.pos_from_cursor(egui::text::CCursor::new(at)).translate(gpos.to_vec2());
                let rb = galley.pos_from_cursor(egui::text::CCursor::new(at + 1)).translate(gpos.to_vec2());
                behind.push(Shape::rect_stroke(Rect::from_min_max(ra.min, rb.max), 0.0, Stroke::new(1.0, cfg.pal.accent), egui::StrokeKind::Outside));
            }
        }
    }
    ui.painter().set(bg_idx, Shape::Vec(behind));
    painter.rect_filled(gutter_rect, 0.0, cfg.pal.bg);

    // walk galley rows: line numbers, indent guides, swatches
    let mut line_no = 0usize;
    let mut at_line_start = true;
    let mut char_idx = 0usize;
    let text_now: &str = text.as_str();
    let gutter_font = FontId::new(cfg.font.size * 0.92, cfg.font.family.clone());
    let cur_line_top = cur_rect.top();
    let colors = &vs.colors.list;
    let regions: Vec<(usize, usize, usize)> = if cfg.fold_buttons && text.len() < 2_000_000 { crate::textops::fold_regions(text, cfg.tab_size.max(1)) } else { Vec::new() };
    let gutter_hovered = ui.input(|i| i.pointer.hover_pos()).map(|p| gutter_rect.contains(p)).unwrap_or(false);
    let mut toggle_fold: Option<usize> = None;
    let mut diff_y: Option<f32> = None;
    let mut color_i = 0usize;
    let mut byte_idx = 0usize;
    for prow in galley.rows.iter() {
        let row_top = gpos.y + prow.pos.y;
        let row_h = prow.rect().height();
        let row_chars = prow.char_count_excluding_newline().0;
        let row_char_start = char_idx;
        let visible = row_top + row_h >= clip.top() && row_top <= clip.bottom() && row_h >= 2.0;
        let row_text_len_bytes: usize = text_now[byte_idx..].chars().take(row_chars).map(|c| c.len_utf8()).sum();
        let row_byte_start = byte_idx;
        if at_line_start {
            line_no += 1;
            if visible {
                let l0 = line_no - 1;
                // changed since save: thin accent bar at the gutter's edge
                if let Some((ma, mb)) = cfg.modified {
                    if l0 == ma {
                        diff_y = Some(row_top);
                    }
                    let x = gutter_rect.right() - 2.5;
                    if l0 >= ma && l0 < mb {
                        painter.vline(x, row_top..=row_top + row_h, Stroke::new(2.5, mix(cfg.pal.accent, cfg.pal.bg, 0.15)));
                    } else if ma == mb && l0 == ma {
                        painter.add(Shape::convex_polygon(
                            vec![Pos2::new(x - 3.0, row_top - 3.0), Pos2::new(x + 1.5, row_top), Pos2::new(x - 3.0, row_top + 3.0)],
                            Color32::from_rgb(0xf0, 0x5d, 0x5d),
                            Stroke::NONE,
                        ));
                    }
                }
                if cfg.bookmarks.contains(&l0) {
                    let cy = row_top + row_h / 2.0;
                    let x0 = gutter_rect.left() + 4.0;
                    painter.add(Shape::convex_polygon(
                        vec![Pos2::new(x0, cy - 6.0), Pos2::new(x0 + 8.0, cy - 6.0), Pos2::new(x0 + 8.0, cy + 6.0), Pos2::new(x0 + 4.0, cy + 2.5), Pos2::new(x0, cy + 6.0)],
                        cfg.pal.accent,
                        Stroke::NONE,
                    ));
                }
                if cfg.line_numbers {
                    let is_cur = (row_top - cur_line_top).abs() < 1.0;
                    let hl_box = mix(cfg.pal.bg, cfg.pal.fg, 0.08);
                    let col = if is_cur { crate::theme::ensure_contrast(cfg.pal.fg, if cfg.sublime_chrome { hl_box } else { cfg.pal.bg }, 6.0) } else { cfg.pal.gutter_fg };
                    if is_cur && cfg.sublime_chrome {
                        // the original draws a box behind the current line's number (reference/Capture.PNG: #2f2f2f)
                        painter.rect_filled(Rect::from_min_max(Pos2::new(gutter_rect.left(), row_top), Pos2::new(gutter_rect.right(), row_top + row_h)), 0.0, hl_box);
                    }
                    painter.text(
                        Pos2::new(gutter_rect.right() - if cfg.sublime_chrome { 10.0 } else { 17.0 }, row_top + row_h / 2.0),
                        egui::Align2::RIGHT_CENTER,
                        line_no.to_string(),
                        gutter_font.clone(),
                        col,
                    );
                }
                // folding: "…" after a folded line, triangle in the gutter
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
                let line_text = &text_now[row_byte_start..row_byte_start + row_text_len_bytes];
                let mut cols = 0usize;
                for ch in line_text.chars() {
                    match ch {
                        ' ' => cols += 1,
                        '\t' => cols += cfg.tab_size - cols % cfg.tab_size,
                        _ => break,
                    }
                }
                if cfg.indent_guides && !line_text.trim().is_empty() {
                    let mut g = cfg.tab_size;
                    while g <= cols && g > 0 {
                        let x = gpos.x + 4.0 + (g - cfg.tab_size) as f32 * char_w + 1.0;
                        text_painter.vline(x, row_top..=row_top + row_h, Stroke::new(1.0, mix(cfg.pal.bg, cfg.pal.fg, 0.08)));
                        g += cfg.tab_size;
                    }
                }
                if cfg.draw_white_space != "none" && visible {
                    let (sel_lo, sel_hi) = vs.cursor.map(|(a, b)| (a.min(b), a.max(b))).unwrap_or((0, 0));
                    let mut col_i = 0usize;
                    let mut char_i = row_char_start;
                    for ch in line_text.chars() {
                        let show = match ch {
                            ' ' | '\t' => cfg.draw_white_space == "all" || (sel_lo != sel_hi && char_i >= sel_lo && char_i < sel_hi),
                            _ => false,
                        };
                        if show {
                            let mark = if ch == '\t' { "→" } else { "·" };
                            let x = gpos.x + 4.0 + col_i as f32 * char_w;
                            text_painter.text(Pos2::new(x, row_top + row_h / 2.0), egui::Align2::LEFT_CENTER, mark, FontId::new(cfg.font.size * 0.7, cfg.font.family.clone()), mix(cfg.pal.bg, cfg.pal.fg, 0.35));
                        }
                        col_i += if ch == '\t' { cfg.tab_size - col_i % cfg.tab_size } else { 1 };
                        char_i += 1;
                        if ch != ' ' && ch != '\t' && cfg.draw_white_space != "all" {
                            // keep scanning; spaces later in the line can still be selected
                        }
                    }
                }
            }
        }
        // colors on this row: gutter swatches + outline style
        let row_byte_end = row_byte_start + row_text_len_bytes;
        let mut dots = 0;
        while color_i < colors.len() && colors[color_i].start < row_byte_end + 1 {
            let c = &colors[color_i];
            if c.start >= row_byte_start && visible {
                if cfg.gutter_swatches && dots < 3 {
                    let x = gutter_rect.right() - 7.0 - dots as f32 * 3.0;
                    let rr = Rect::from_center_size(Pos2::new(x, row_top + row_h / 2.0), egui::vec2(6.0, 6.0));
                    painter.rect_filled(rr, 2.0, c.color.to_color32());
                    painter.rect_stroke(rr, 2.0, Stroke::new(1.0, mix(cfg.pal.bg, cfg.pal.fg, 0.3)), egui::StrokeKind::Outside);
                    dots += 1;
                }
                if cfg.colorizer && cfg.color_style == ColorStyle::Outline {
                    let a = row_char_start + text_now[row_byte_start..c.start].chars().count();
                    let b = a + text_now[c.start..c.end.min(text_now.len())].chars().count();
                    let ra = galley.pos_from_cursor(egui::text::CCursor::new(a)).translate(gpos.to_vec2());
                    let rb = galley.pos_from_cursor(egui::text::CCursor::new(b)).translate(gpos.to_vec2());
                    let r = Rect::from_min_max(ra.min, Pos2::new(rb.max.x, ra.max.y)).expand2(egui::vec2(2.0, 0.0));
                    text_painter.rect_stroke(r, 3.0, Stroke::new(2.0, c.color.to_color32()), egui::StrokeKind::Outside);
                }
            }
            color_i += 1;
        }
        // advance (galley rows: newline counts as one char at end of row)
        char_idx += row_chars;
        byte_idx += row_text_len_bytes;
        if prow.ends_with_newline {
            char_idx += 1;
            byte_idx += 1;
        }
        at_line_start = prow.ends_with_newline;
    }

    if let Some(l0) = toggle_fold {
        if let Some(pos) = vs.folds.iter().position(|&(a, _)| a == l0) {
            vs.folds.remove(pos);
        } else if let Some(&(h, l, _)) = regions.iter().find(|r| r.0 == l0) {
            vs.folds.push((h, l));
            // keep the cursor out of the lines that just disappeared
            if let Some((hc, _)) = vs.cursor {
                let cl = text_now[..char_to_byte(text_now, hc)].matches('\n').count();
                if cl > h && cl <= l {
                    let mut start = 0usize;
                    for (n, ln) in text_now.split('\n').enumerate() {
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

    // Toggle Diff Hunk: the lines from the last save, beside the change
    if !cfg.diff_old.is_empty() {
        if let Some(y) = diff_y {
            let lines: Vec<&str> = cfg.diff_old.lines().take(8).collect();
            if !lines.is_empty() {
                let font = FontId::new(cfg.font.size * 0.92, cfg.font.family.clone());
                let w = 280.0_f32.min((text_rect.width() - 24.0).max(40.0));
                let h = lines.len() as f32 * cfg.line_height + 6.0;
                let x = (text_rect.right() - w - 12.0).max(text_rect.left() + 8.0);
                let r = Rect::from_min_size(Pos2::new(x, y), egui::vec2(w, h));
                text_painter.rect_filled(r, 3.0, Color32::from_rgba_unmultiplied(0x3a, 0x18, 0x18, 230));
                text_painter.rect_stroke(r, 3.0, Stroke::new(1.0, Color32::from_rgb(0xa0, 0x40, 0x40)), egui::StrokeKind::Outside);
                for (i, line) in lines.iter().enumerate() {
                    let shown: String = line.chars().take(48).collect();
                    text_painter.text(
                        Pos2::new(r.left() + 6.0, r.top() + 3.0 + i as f32 * cfg.line_height + cfg.line_height * 0.5),
                        egui::Align2::LEFT_CENTER,
                        format!("− {shown}"),
                        font.clone(),
                        Color32::from_rgb(0xf0, 0xb0, 0xb0),
                    );
                }
            }
        }
    }
    // folded tag attributes: a "…" where the attributes were
    let mut unfold_attr: Option<usize> = None;
    if vs.attr_hash == text_hash {
        for (i, &(a, _)) in vs.attr_folds.iter().enumerate() {
            let ch = byte_to_char(text, a);
            let pe = galley.pos_from_cursor(egui::text::CCursor::new(ch)).translate(gpos.to_vec2());
            let mr = Rect::from_min_size(Pos2::new(pe.left(), pe.top()), egui::vec2(18.0, cfg.line_height.min(16.0)));
            text_painter.rect_filled(mr, 2.0, mix(cfg.pal.bg, cfg.pal.fg, 0.2));
            text_painter.text(mr.center(), egui::Align2::CENTER_CENTER, "…", cfg.font.clone(), mix(cfg.pal.bg, cfg.pal.fg, 0.75));
            if ui.interact(mr, id.with(("attrfold", i)), Sense::click()).clicked() {
                unfold_attr = Some(i);
            }
        }
    }
    if let Some(i) = unfold_attr {
        vs.attr_folds.remove(i);
    }

    // diagnostics squiggles and gutter markers
    if let Some(diags) = cfg.diags {
        let line_starts: Vec<usize> = std::iter::once(0).chain(text_now.char_indices().filter(|(_, c)| *c == '\n').map(|(i, _)| i + 1)).collect();
        for d in diags {
            let Some(&ls) = line_starts.get(d.line) else { continue };
            let line_end = line_starts.get(d.line + 1).map(|e| e - 1).unwrap_or(text_now.len());
            let line = &text_now[ls..line_end.max(ls)];
            let c0 = byte_to_char(text_now, ls) + crate::lsp::char_col_from_utf16(line, d.col);
            let c1 = if d.end_line == d.line {
                byte_to_char(text_now, ls) + crate::lsp::char_col_from_utf16(line, d.end_col).max(crate::lsp::char_col_from_utf16(line, d.col) + 1)
            } else {
                byte_to_char(text_now, line_end)
            };
            let ra = galley.pos_from_cursor(egui::text::CCursor::new(c0)).translate(gpos.to_vec2());
            let rb = galley.pos_from_cursor(egui::text::CCursor::new(c1)).translate(gpos.to_vec2());
            let col = match d.severity {
                1 => Color32::from_rgb(0xf0, 0x5d, 0x5d),
                2 => Color32::from_rgb(0xf5, 0xb9, 0x42),
                _ => Color32::from_rgb(0x5a, 0xb0, 0xf6),
            };
            let y = ra.bottom() - 1.0;
            let x1 = if (rb.top() - ra.top()).abs() < 1.0 { rb.left().max(ra.left() + char_w) } else { ra.left() + char_w * 4.0 };
            let mut pts = Vec::new();
            let mut x = ra.left();
            let mut up = true;
            while x <= x1 {
                pts.push(Pos2::new(x, if up { y - 1.5 } else { y + 1.0 }));
                x += 3.0;
                up = !up;
            }
            if pts.len() >= 2 {
                text_painter.add(Shape::line(pts, Stroke::new(1.2, col)));
            }
            if ra.top() >= clip.top() && ra.top() <= clip.bottom() {
                painter.circle_filled(Pos2::new(gutter_rect.left() + 6.0, ra.center().y), 3.5, col);
            }
        }
    }

    // rulers (View ▸ Ruler)
    for &col in cfg.rulers {
        let x = gpos.x + 4.0 + col as f32 * char_w;
        if x > text_rect.left() && x < text_rect.right() {
            text_painter.vline(x, text_rect.y_range(), Stroke::new(1.0, mix(cfg.pal.bg, cfg.pal.fg, 0.12)));
        }
    }

    // gutter separator
    painter.vline(gutter_rect.right() - 1.0, gutter_rect.y_range(), Stroke::new(1.0, mix(cfg.pal.bg, cfg.pal.fg, 0.04)));

    // hover & alt-click on colors
    if let Some(pp) = ui.input(|i| i.pointer.hover_pos()) {
        if text_rect.contains(pp) {
            let cc = galley.cursor_from_pos(pp - gpos);
            let ch = cc.index.0;
            out.hover_char = Some(ch);
            let b = char_to_byte(text_now, ch);
            let hit = vs.colors.at(b).or_else(|| if b > 0 { vs.colors.at(b - 1) } else { None }).cloned();
            if let Some(cm) = hit {
                if cfg.colorizer {
                    let alt = ui.input(|i| i.modifiers.alt);
                    if alt && ui.input(|i| i.pointer.primary_clicked()) {
                        out.color_edit = Some(cm.clone());
                    }
                    egui::Tooltip::always_open(ui.ctx().clone(), ui.layer_id(), id.with("color_tip"), egui::PopupAnchor::Pointer).show(|ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(egui::vec2(44.0, 44.0), Sense::hover());
                            checker(ui.painter(), r);
                            ui.painter().rect_filled(r, 6.0, cm.color.to_color32());
                            ui.vertical(|ui| {
                                ui.monospace(cm.color.to_hex());
                                ui.monospace(cm.color.to_rgb_css());
                                ui.monospace(cm.color.to_hsl_css());
                            });
                        });
                        ui.small("Alt+Click to edit this color");
                    });
                }
            }
        }
    }
    // gutter swatch click opens the color editor for that line's first color
    let gresp = ui.interact(gutter_rect, id.with("gutter"), Sense::click());
    if gresp.clicked() {
        if let Some(pp) = gresp.interact_pointer_pos() {
            let cc = galley.cursor_from_pos(egui::vec2(0.0, pp.y - gpos.y));
            let b = char_to_byte(text_now, cc.index.0);
            if let Some(c) = vs.colors.list.iter().find(|c| c.start >= b && !text_now[b..c.start].contains('\n')) {
                out.color_edit = Some(c.clone());
            }
        }
    }

    // minimap
    if cfg.minimap && mm_w > 0.0 {
        minimap(ui, id, mm_rect, vs, cfg, line_count, text_now);
    }
    out
}

pub fn checker(p: &egui::Painter, r: Rect) {
    let s = 6.0;
    let mut y = r.top();
    let mut row = 0;
    while y < r.bottom() {
        let mut x = r.left() + if row % 2 == 0 { 0.0 } else { s };
        while x < r.right() {
            let rr = Rect::from_min_size(Pos2::new(x, y), egui::vec2(s, s)).intersect(r);
            p.rect_filled(rr, 0.0, Color32::from_gray(200));
            x += s * 2.0;
        }
        y += s;
        row += 1;
    }
}

fn minimap(ui: &mut egui::Ui, id: egui::Id, rect: Rect, vs: &mut ViewState, cfg: &ViewCfg, line_count: usize, text: &str) {
    let p = ui.painter().with_clip_rect(rect);
    p.rect_filled(rect, 0.0, cfg.pal.bg);
    let lh = 2.0f32; // minimap line height in px (measured: attachments/picture-1.png, 3 lines in 6 px)
    let cw = 0.85f32; // px per character (measured: 73 characters span 62 px)
    let total_h = line_count as f32 * lh;
    let frac = if vs.content_h > vs.view_h { (vs.scroll_y / (vs.content_h - vs.view_h)).clamp(0.0, 1.0) } else { 0.0 };
    let overflow = (total_h - rect.height()).max(0.0);
    let mm_off = frac * overflow;
    let first = (mm_off / lh) as usize;
    let last = ((mm_off + rect.height()) / lh) as usize + 1;
    let hl = &vs.hl;
    for li in first..last.min(hl.spans.len()) {
        let y = rect.top() + li as f32 * lh - mm_off;
        let ls = hl.line_starts[li];
        for (s, e, st) in &hl.spans[li] {
            let col = Color32::from_rgba_unmultiplied(st.foreground.r, st.foreground.g, st.foreground.b, 150);
            let a = (ls + s).min(text.len());
            let b = (ls + e).min(text.len());
            let Some(piece) = text.get(a..b) else { continue };
            // draw runs of non-space chars; columns approximated by bytes (tabs = tab_size)
            let mut col_x = 0usize;
            if let Some(prefix) = text.get(ls..a) {
                for ch in prefix.chars() {
                    col_x += if ch == '\t' { cfg.tab_size } else { 1 };
                }
            }
            let mut run_start: Option<usize> = None;
            for ch in piece.chars().chain(std::iter::once(' ')) {
                if ch.is_whitespace() {
                    if let Some(rs) = run_start.take() {
                        let x = rect.left() + 6.0 + rs as f32 * cw;
                        let w = ((col_x - rs) as f32 * cw).min(rect.right() - x);
                        if w > 0.0 {
                            p.rect_filled(Rect::from_min_size(Pos2::new(x, y), egui::vec2(w, lh - 0.8)), 0.0, col);
                        }
                    }
                } else if run_start.is_none() {
                    run_start = Some(col_x);
                }
                col_x += if ch == '\t' { cfg.tab_size } else { 1 };
            }
        }
    }
    // viewport box (original: always_show_minimap_viewport = false → shown on hover)
    let resp = ui.interact(rect, id.with("minimap"), Sense::click_and_drag());
    let view_frac = if vs.content_h > 0.0 { (vs.view_h / vs.content_h).min(1.0) } else { 1.0 };
    let vb_h = (total_h.max(rect.height().min(total_h)) * view_frac).max(12.0).min(rect.height());
    let vb_top = rect.top() + frac * (total_h.min(rect.height()) - vb_h).max(0.0);
    // viewport colour: the minimap control's built-in default in sub_140387134
    // (u32 0x60444444 at +0x120 → r = g = b = 0x44, alpha 0x60)
    if resp.hovered() || resp.dragged() {
        p.rect_filled(Rect::from_min_size(Pos2::new(rect.left(), vb_top), egui::vec2(rect.width(), vb_h)), 0.0, if cfg.sublime_chrome { Color32::from_rgba_unmultiplied(255, 255, 255, 30) } else { Color32::from_rgba_unmultiplied(0x44, 0x44, 0x44, 0x60) });
    }
    let max_scroll = (vs.content_h - vs.view_h).max(0.0);
    let track = (total_h.min(rect.height()) - vb_h).max(1.0);
    if resp.drag_started() {
        if let Some(pp) = resp.interact_pointer_pos() {
            // pressing inside the viewport box grabs it (sub_1403876e2)
            vs.mm_grab = if pp.y >= vb_top && pp.y <= vb_top + vb_h { Some(pp.y - vb_top) } else { None };
        }
    }
    if resp.dragged() {
        if let (Some(grab), Some(pp)) = (vs.mm_grab, resp.interact_pointer_pos()) {
            let top = (pp.y - grab - rect.top()).clamp(0.0, track);
            vs.set_scroll = Some(top / track * max_scroll);
        }
    }
    if resp.drag_stopped() {
        vs.mm_grab = None;
    }
    let pressed_outside = resp.clicked() || (resp.dragged() && vs.mm_grab.is_none());
    if pressed_outside {
        if let Some(pp) = resp.interact_pointer_pos() {
            // minimap_scroll_to_clicked_text = true: centre the clicked line,
            // offset = half the visible height (0.5 at 0x1405aa1d8)
            let line = ((pp.y - rect.top() + mm_off) / lh).max(0.0);
            let y = line * cfg.line_height - vs.view_h * 0.5;
            vs.set_scroll = Some(y.clamp(0.0, max_scroll));
        }
    }
    p.vline(rect.left(), rect.y_range(), Stroke::new(1.0, mix(cfg.pal.bg, cfg.pal.fg, 0.05)));
}

/// Highlight a code snippet once (for markdown preview code blocks).
pub fn highlight_snippet(code: &str, lang: &str, ss: &SyntaxSet, theme: &Theme, font: FontId, fg: Color32) -> LayoutJob {
    use syntect::easy::HighlightLines;
    let syn = ss.find_syntax_by_token(lang).unwrap_or_else(|| ss.find_syntax_plain_text());
    let mut h = HighlightLines::new(syn, theme);
    let mut job = LayoutJob::default();
    for line in code.split_inclusive('\n') {
        match h.highlight_line(line, ss) {
            Ok(parts) => {
                for (st, piece) in parts {
                    job.append(piece, 0.0, TextFormat {
                        font_id: font.clone(),
                        color: Color32::from_rgb(st.foreground.r, st.foreground.g, st.foreground.b),
                        italics: st.font_style.contains(FontStyle::ITALIC),
                        ..Default::default()
                    });
                }
            }
            Err(_) => job.append(line, 0.0, TextFormat { font_id: font.clone(), color: fg, ..Default::default() }),
        }
    }
    job
}
