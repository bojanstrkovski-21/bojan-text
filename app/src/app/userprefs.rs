//! The person's own Sublime Text preferences (Packages/User/Preferences.sublime-settings).
//! Like in Sublime, what is set there wins; Bojan Text re-reads the file whenever it changes.
//! Only settings that Bojan Text has an equivalent for are used; the rest is ignored for now.

use super::*;
use serde_json::{Map, Value};

pub fn prefs_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("Sublime Text").join("Packages").join("User").join("Preferences.sublime-settings"))
}

pub fn load_user_prefs() -> Map<String, Value> {
    let Some(path) = prefs_path() else { return Map::new() };
    let Ok(text) = std::fs::read_to_string(&path) else { return Map::new() };
    match serde_json::from_str::<Value>(&userkeys::clean_json(&text)) {
        Ok(Value::Object(m)) => m,
        _ => Map::new(),
    }
}

fn num(m: &Map<String, Value>, k: &str) -> Option<f64> {
    match m.get(k)? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().parse().ok(),
        _ => None,
    }
}

/// true / false, also written as the text "true" / "false" (Sublime accepts both)
fn flag(m: &Map<String, Value>, k: &str) -> Option<bool> {
    match m.get(k)? {
        Value::Bool(b) => Some(*b),
        Value::String(s) if s.eq_ignore_ascii_case("true") => Some(true),
        Value::String(s) if s.eq_ignore_ascii_case("false") => Some(false),
        _ => None,
    }
}

fn norm(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()
}

/// The regular font file of a family ("JetBrains Mono" -> .../JetBrainsMono-Regular.ttf), if installed.
pub fn find_font_file(family: &str) -> Option<String> {
    let want = norm(family);
    if want.is_empty() {
        return None;
    }
    let mut dirs = Vec::new();
    if let Some(w) = std::env::var_os("WINDIR") {
        dirs.push(PathBuf::from(w).join("Fonts"));
    }
    if let Some(l) = std::env::var_os("LOCALAPPDATA") {
        dirs.push(PathBuf::from(l).join("Microsoft").join("Windows").join("Fonts"));
    }
    let mut best: Option<(usize, PathBuf)> = None;
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let ext = p.extension().map(|x| x.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
            if ext != "ttf" && ext != "otf" {
                continue;
            }
            let stem = norm(&p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
            // "jetbrainsmonoregular" is the plain family; "...nerdfontregular", "...propo..." are other families
            let rank = if stem == format!("{want}regular") {
                0
            } else if stem == want {
                1
            } else {
                continue;
            };
            if best.as_ref().map(|(r, _)| rank < *r).unwrap_or(true) {
                best = Some((rank, p));
            }
        }
    }
    best.map(|(_, p)| p.to_string_lossy().to_string())
}

/// "Packages/Color Scheme - Default/Mariana.sublime-color-scheme" -> "Mariana"
fn scheme_stem(v: &str) -> String {
    let name = v.rsplit(['/', '\\']).next().unwrap_or(v);
    name.trim_end_matches(".sublime-color-scheme").trim_end_matches(".tmTheme").to_string()
}

/// Look for `<stem>.sublime-color-scheme` in the person's loose package folders.
fn find_scheme_file(stem: &str) -> Option<(PathBuf, String)> {
    let appdata = std::env::var_os("APPDATA")?;
    let pk = PathBuf::from(appdata).join("Sublime Text").join("Packages");
    for e in std::fs::read_dir(&pk).ok()?.flatten() {
        let f = e.path().join(format!("{stem}.sublime-color-scheme"));
        if f.is_file() {
            return Some((f, e.file_name().to_string_lossy().to_string()));
        }
    }
    None
}

impl App {
    /// Apply the person's Preferences.sublime-settings to Bojan Text's own settings.
    pub(super) fn apply_user_prefs(&mut self) {
        let m = load_user_prefs();
        if m.is_empty() {
            return;
        }
        if let Some(sz) = num(&m, "font_size") {
            // Sublime's size is in points; the original shows 11 pt as 14.67 px (mechanics.json)
            self.s.theme.editor_font_size = ((sz * 96.0 / 72.0 * 100.0).round() / 100.0) as f32;
        }
        let (top, bottom) = (num(&m, "line_padding_top"), num(&m, "line_padding_bottom"));
        if top.is_some() || bottom.is_some() {
            self.s.theme.line_padding = (top.unwrap_or(0.0) + bottom.unwrap_or(0.0)) as f32;
        }
        if let Some(b) = flag(&m, "highlight_line") {
            self.s.highlight_line = b;
        }
        if let Some(b) = flag(&m, "fold_buttons") {
            self.s.fold_buttons = b;
        }
        if let Some(b) = flag(&m, "word_wrap") {
            self.s.word_wrap = b;
        }
        if let Some(Value::String(s)) = m.get("draw_white_space") {
            self.s.draw_white_space = s.clone();
        }
        if let Some(b) = flag(&m, "draw_indent_guides") {
            self.s.draw_indent_guides = b;
        }
        if let Some(b) = flag(&m, "match_brackets") {
            self.s.match_brackets = b;
        }
        if let Some(b) = flag(&m, "match_brackets_angle") {
            self.s.match_brackets_angle = b;
        }
        if let Some(b) = flag(&m, "match_tags") {
            self.s.match_tags = b;
        }
        if let Some(b) = flag(&m, "trim_trailing_white_space_on_save") {
            self.s.trim_trailing_white_space_on_save = b;
        }
        if let Some(b) = flag(&m, "ensure_newline_at_eof_on_save") {
            self.s.ensure_newline_at_eof_on_save = b;
        }
        if let Some(Value::String(s)) = m.get("default_encoding") {
            self.s.default_encoding = s.clone();
        }
        if let Some(Value::String(s)) = m.get("fallback_encoding") {
            self.s.fallback_encoding = s.clone();
        }
        if let Some(Value::String(s)) = m.get("default_line_ending") {
            self.s.default_line_ending = s.clone();
        }
        if let Some(n) = num(&m, "scroll_speed") {
            self.s.scroll_speed = n as f32;
        }
        if let Some(b) = flag(&m, "show_encoding") { self.s.show_encoding = b; }
        if let Some(b) = flag(&m, "show_line_endings") { self.s.show_line_endings = b; }
        if let Some(b) = flag(&m, "show_indentation") { self.s.show_indentation = b; }
        if let Some(b) = flag(&m, "show_syntax") { self.s.show_syntax = b; }
        if let Some(b) = flag(&m, "reload_files_on_change") { self.s.reload_file_on_change = b; }
        if let Some(b) = flag(&m, "save_on_focus_lost") { self.s.save_on_focus_lost = b; }
        if let Some(b) = flag(&m, "sidebar_on_right") { self.s.sidebar_on_right = b; }
        if let Some(b) = flag(&m, "highlight_modified_tabs") { self.s.highlight_modified_tabs = b; }
        if let Some(b) = flag(&m, "hide_new_tab_button") { self.s.hide_new_tab_button = b; }
        if let Some(b) = flag(&m, "block_caret") { self.s.block_caret = b; }
        if let Some(n) = num(&m, "ui_scale") {
            if n > 0.0 {
                self.s.theme.ui_font_size = (13.0 * n as f32).clamp(10.0, 22.0);
            }
        }
        if let Some(n) = num(&m, "tab_size") {
            self.s.tab_size = (n as usize).clamp(1, 16);
        }
        if let Some(b) = flag(&m, "translate_tabs_to_spaces") {
            self.s.translate_tabs = b;
        }
        if let Some(Value::Array(a)) = m.get("rulers") {
            self.s.rulers = a.iter().filter_map(|v| v.as_u64()).map(|v| v as usize).collect();
        }
        if let Some(Value::String(st)) = m.get("file_tab_style") {
            self.s.theme.tab_style = match st.as_str() {
                "square" => theme::TabStyle::Square,
                "plain" => theme::TabStyle::Underline,
                _ => theme::TabStyle::Rounded,
            };
        }
        if let Some(Value::String(face)) = m.get("font_face") {
            let found = find_font_file(face);
            if found != self.s.font_file {
                self.s.font_file = found;
                self.fonts_dirty = true;
            }
        }
        if let Some(Value::String(cs)) = m.get("color_scheme") {
            self.user_scheme = Some(scheme_stem(cs));
        }
        let found = self.select_user_scheme();
        self.user_scheme_pending = self.user_scheme.is_some() && !found;
    }

    /// Switch to the colour scheme named in the person's preferences, once it is known.
    pub(super) fn select_user_scheme(&mut self) -> bool {
        let Some(stem) = self.user_scheme.clone() else { return false };
        if !self.schemes.iter().any(|s| norm(&s.name) == norm(&stem)) {
            if let Some((file, pkg)) = find_scheme_file(&stem) {
                if let Ok(text) = std::fs::read_to_string(&file) {
                    if let Some(sc) = highlight::load_sublime_scheme(&text, &stem, &format!("Sublime: {pkg}")) {
                        self.schemes.push(sc);
                    }
                }
            }
        }
        if let Some(i) = self.schemes.iter().position(|s| norm(&s.name) == norm(&stem)) {
            // a scheme file is known by its "name" ("rsms dark"), the setting by the file name ("rsms-dark")
            self.scheme_idx = i;
            self.s.scheme = self.schemes[i].name.clone();
            return true;
        }
        false
    }

    /// Like Sublime, read the preferences again whenever the file changes (looked at every 2 seconds).
    pub(super) fn reload_user_prefs(&mut self) {
        if self.user_prefs_check.elapsed().as_secs_f32() < 2.0 {
            return;
        }
        self.user_prefs_check = Instant::now();
        let m = prefs_path().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok());
        if m != self.user_prefs_mtime {
            self.user_prefs_mtime = m;
            self.apply_user_prefs();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_values_written_as_text_or_numbers() {
        let v: Value = serde_json::from_str(r#"{"word_wrap": "false", "font_size": "13", "highlight_line": true}"#).unwrap();
        let m = v.as_object().unwrap().clone();
        assert_eq!(flag(&m, "word_wrap"), Some(false));
        assert_eq!(flag(&m, "highlight_line"), Some(true));
        assert_eq!(num(&m, "font_size"), Some(13.0));
        assert_eq!(scheme_stem("Packages/Color Scheme - Default/Mariana.sublime-color-scheme"), "Mariana");
        assert_eq!(scheme_stem("rsms-dark.sublime-color-scheme"), "rsms-dark");
    }
}
