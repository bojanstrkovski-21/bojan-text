//! The person's own Sublime Text key bindings (Packages/User/Default (Windows).sublime-keymap).
//! They win over the original's defaults, like in Sublime Text. Only single-key bindings without a
//! context are read; the command is turned into the matching Bojan Text command.

use super::*;

/// Remove // and /* */ comments and trailing commas so the file parses as JSON.
pub(super) fn clean_json(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let c: Vec<char> = text.chars().collect();
    let mut i = 0;
    let mut in_str = false;
    while i < c.len() {
        let ch = c[i];
        if in_str {
            out.push(ch);
            if ch == '\\' && i + 1 < c.len() {
                out.push(c[i + 1]);
                i += 1;
            } else if ch == '"' {
                in_str = false;
            }
        } else if ch == '"' {
            in_str = true;
            out.push(ch);
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i + 1 < c.len() && !(c[i] == '*' && c[i + 1] == '/') {
                i += 1;
            }
            i += 2;
            continue;
        } else {
            out.push(ch);
        }
        i += 1;
    }
    // trailing commas before ] or }
    let mut res = String::with_capacity(out.len());
    let o: Vec<char> = out.chars().collect();
    for (k, ch) in o.iter().enumerate() {
        if *ch == ',' {
            let next = o[k + 1..].iter().find(|x| !x.is_whitespace());
            if matches!(next, Some(']') | Some('}')) {
                continue;
            }
        }
        res.push(*ch);
    }
    res
}

fn parse_key(name: &str) -> Option<Key> {
    let n = name.to_ascii_lowercase();
    let k = match n.as_str() {
        "up" => Key::ArrowUp,
        "down" => Key::ArrowDown,
        "left" => Key::ArrowLeft,
        "right" => Key::ArrowRight,
        "pageup" => Key::PageUp,
        "pagedown" => Key::PageDown,
        "space" => Key::Space,
        "tab" => Key::Tab,
        "enter" => Key::Enter,
        "escape" => Key::Escape,
        "backspace" => Key::Backspace,
        "delete" => Key::Delete,
        "insert" => Key::Insert,
        "home" => Key::Home,
        "end" => Key::End,
        "equals" | "=" => Key::Equals,
        "minus" | "-" => Key::Minus,
        "plus" | "+" => Key::Plus,
        "comma" | "," => Key::Comma,
        "period" | "." => Key::Period,
        "slash" | "/" => Key::Slash,
        "backquote" | "`" => Key::Backtick,
        "[" => Key::OpenBracket,
        "]" => Key::CloseBracket,
        ";" => Key::Semicolon,
        _ => return Key::from_name(&n.to_ascii_uppercase()).or_else(|| Key::from_name(&n)),
    };
    Some(k)
}

/// "shift+alt+down" -> shortcut (Ctrl is Command, which is Ctrl on Windows)
pub fn parse_shortcut(text: &str) -> Option<KeyboardShortcut> {
    let mut mods = Modifiers::NONE;
    let parts: Vec<&str> = text.split('+').collect();
    let (key, mod_parts) = parts.split_last()?;
    for m in mod_parts {
        match m.to_ascii_lowercase().as_str() {
            "ctrl" | "control" | "primary" => mods = mods | Modifiers::COMMAND,
            "shift" => mods = mods | Modifiers::SHIFT,
            "alt" => mods = mods | Modifiers::ALT,
            _ => return None,
        }
    }
    Some(KeyboardShortcut::new(mods, parse_key(key)?))
}

/// "Ctrl+K, Ctrl+U" → the two halves. A single shortcut returns None.
pub fn parse_pair(text: &str) -> Option<(KeyboardShortcut, KeyboardShortcut)> {
    let (a, b) = text.split_once(", ")?;
    Some((parse_shortcut(a.trim())?, parse_shortcut(b.trim())?))
}

/// The original's command (with its arguments) as a Bojan Text command id.
fn map_command(cmd: &str, args: &serde_json::Value) -> Option<String> {
    let flag = |k: &str| args.get(k).and_then(|v| v.as_bool());
    let id = match cmd {
        "select_lines" => {
            if flag("forward") == Some(false) {
                "add_line_prev"
            } else {
                "add_line_next"
            }
        }
        "split_selection_into_lines" => "split_lines",
        "find_under_expand" => "quick_add_next",
        "find_under_expand_skip" => "quick_skip_next",
        "find_all_under" => "find_all_under",
        "find_under" => "quick_find",
        "find_under_prev" => "quick_find_prev",
        "toggle_comment" => {
            if flag("block") == Some(true) {
                "block_comment"
            } else {
                "comment"
            }
        }
        "duplicate_line" => "dup_line",
        "join_lines" => "join_lines",
        "swap_line_up" => "swap_up",
        "swap_line_down" => "swap_down",
        "transpose" => "transpose",
        "indent" => "indent",
        "unindent" => "unindent",
        "toggle_side_bar" => "toggle_sidebar",
        "new_file" => "new",
        "prompt_open_file" => "open",
        "save" => "save",
        "prompt_save_as" => "save_as",
        "close_file" | "close" => "close",
        "next_view" => "next_tab",
        "prev_view" => "prev_tab",
        "soft_undo" => "soft_undo",
        "soft_redo" => "soft_redo",
        "upper_case" => "upper",
        "lower_case" => "lower",
        "wrap_lines" => "wrap_at:0",
        "toggle_full_screen" => "fullscreen",
        "toggle_distraction_free" => "distraction_free",
        "goto_definition" => "goto_def",
        "goto_reference" => "goto_reference",
        "next_bookmark" => "next_bookmark",
        "prev_bookmark" => "prev_bookmark",
        "toggle_bookmark" => "toggle_bookmark",
        "clear_bookmarks" => "clear_bookmarks",
        "select_all_bookmarks" => "select_all_bookmarks",
        "sort_lines" => {
            if flag("case_sensitive") == Some(true) {
                "sort_case"
            } else {
                "sort_lines"
            }
        }
        "show_overlay" => {
            let o = args.get("overlay").and_then(|v| v.as_str()).unwrap_or("");
            let t = args.get("text").and_then(|v| v.as_str()).unwrap_or("");
            match (o, t) {
                ("command_palette", _) => "palette_cmd",
                ("goto", "@") => "goto_symbol",
                ("goto", ":") => "goto_line",
                ("goto", "#") => "goto_words",
                ("goto", _) => "goto_anything",
                _ => return None,
            }
        }
        _ => return None,
    };
    Some(id.to_string())
}

pub fn user_keymap_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(appdata).join("Sublime Text").join("Packages").join("User").join("Default (Windows).sublime-keymap"))
}

/// Read the person's key bindings; anything that can't be read or mapped is skipped.
pub fn load_user_keymap() -> Vec<(KeyboardShortcut, String)> {
    let Some(path) = user_keymap_path() else { return Vec::new() };
    let Ok(text) = std::fs::read_to_string(&path) else { return Vec::new() };
    let Ok(serde_json::Value::Array(items)) = serde_json::from_str::<serde_json::Value>(&clean_json(&text)) else { return Vec::new() };
    let mut out = Vec::new();
    for it in items {
        let Some(keys) = it.get("keys").and_then(|k| k.as_array()) else { continue };
        if keys.len() != 1 || it.get("context").is_some() {
            continue;
        }
        let Some(sc) = keys[0].as_str().and_then(parse_shortcut) else { continue };
        let Some(cmd) = it.get("command").and_then(|c| c.as_str()) else { continue };
        let null = serde_json::Value::Null;
        if let Some(id) = map_command(cmd, it.get("args").unwrap_or(&null)) {
            out.push((sc, id));
        }
    }
    out
}

/// "Alt+Shift+Down", the way Sublime writes it in its menus
pub(super) fn label(sc: &KeyboardShortcut) -> String {
    let mut s = String::new();
    if sc.modifiers.command {
        s.push_str("Ctrl+");
    }
    if sc.modifiers.alt {
        s.push_str("Alt+");
    }
    if sc.modifiers.shift {
        s.push_str("Shift+");
    }
    s.push_str(match sc.logical_key {
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::PageUp => "PageUp",
        Key::PageDown => "PageDown",
        other => other.name(),
    });
    s
}

impl App {
    /// Sublime reloads its key bindings whenever a *.sublime-keymap file changes (0x140101e2c sets the
    /// reload flag, 0x140101bba runs reload_key_bindings_callback). Look at the person's file every 2 seconds.
    pub(super) fn reload_user_keys(&mut self) {
        if self.user_keys_check.elapsed().as_secs_f32() < 2.0 {
            return;
        }
        self.user_keys_check = Instant::now();
        let m = user_keymap_path().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok());
        if m != self.user_keys_mtime {
            self.user_keys_mtime = m;
            self.user_keys = load_user_keymap();
        }
    }

    /// The shortcut shown in a menu: a change made in Preferences, then the person's Sublime
    /// binding, then the original.
    pub(super) fn key_label(&self, id: &str, original: &str) -> String {
        if let Some((k, _)) = self.s.key_overrides.iter().find(|(_, i)| i == id) {
            return k.clone();
        }
        self.user_keys.iter().find(|(_, i)| i == id).map(|(sc, _)| label(sc)).unwrap_or_else(|| original.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sublime_style_keymap() {
        let text = "[\n\t// my keys\n\t{ \"keys\": [\"shift+alt+down\"], \"command\": \"select_lines\", \"args\": {\"forward\": true} },\n\t{ \"keys\": [\"shift+alt+up\"], \"command\": \"select_lines\", \"args\": {\"forward\": false} },\n]";
        let v: serde_json::Value = serde_json::from_str(&clean_json(text)).unwrap();
        let first = &v[0];
        assert_eq!(map_command("select_lines", &first["args"]).as_deref(), Some("add_line_next"));
        let sc = parse_shortcut("shift+alt+down").unwrap();
        assert_eq!(sc, KeyboardShortcut::new(Modifiers::ALT | Modifiers::SHIFT, Key::ArrowDown));
        assert_eq!(label(&sc), "Alt+Shift+Down");
        let (a, b) = parse_pair("Ctrl+K, Ctrl+U").unwrap();
        assert_eq!(a, KeyboardShortcut::new(Modifiers::COMMAND, Key::K));
        assert_eq!(b, KeyboardShortcut::new(Modifiers::COMMAND, Key::U));
        assert!(parse_pair("Alt+Shift+Down").is_none());
    }
}
