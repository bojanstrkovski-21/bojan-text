//! Keyboard shortcuts, following the original's Windows key map
//! (Default (Windows).sublime-keymap), including Ctrl+K chords.

use super::features::BottomPanel;
use super::*;

impl App {
    /// Store a shortcut for `id`, taking it away from any other command that used it.
    fn save_shortcut(&mut self, id: String, text: String) {
        let clash: Vec<String> = self
            .commands()
            .into_iter()
            .filter(|(_, cid, orig)| *cid != id && self.key_label(cid, orig) == text)
            .map(|(_, cid, _)| cid.to_string())
            .collect();
        for cid in &clash {
            self.s.key_overrides.retain(|(_, c)| c != cid);
            self.s.key_overrides.push((String::new(), cid.clone()));
        }
        self.s.key_overrides.retain(|(_, c)| c != &id);
        self.s.key_overrides.push((text.clone(), id));
        self.key_capture = None;
        self.key_capture_first = None;
        let msg = if clash.is_empty() { format!("Shortcut set to {text}") } else { format!("{text} now runs this command. The other command has no shortcut.") };
        self.status = Some((msg, Instant::now()));
    }

    /// Preferences is waiting for a new shortcut. Ctrl+K or Ctrl+J waits for a second
    /// key and stores the pair ("Ctrl+K, Ctrl+U"). Escape cancels. Returns true when
    /// ordinary shortcuts should not run this frame.
    fn capture_shortcut(&mut self, ctx: &egui::Context) -> bool {
        let Some(id) = self.key_capture.clone() else { return false };
        let pressed = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } => Some((*key, *modifiers)),
                _ => None,
            })
        });
        let Some((key, modifiers)) = pressed else { return true };
        if key == Key::Escape && modifiers == Modifiers::NONE {
            self.key_capture = None;
            self.key_capture_first = None;
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))));
            return true;
        }
        let name = key.name();
        if matches!(name, "Alt" | "Ctrl" | "Shift" | "Command" | "Super" | "Meta") {
            return true;
        }
        let text = userkeys::label(&KeyboardShortcut::new(modifiers, key));
        let starter = self.key_capture_first.is_none() && modifiers == Modifiers::COMMAND && (key == Key::K || key == Key::J);
        if starter {
            self.key_capture_first = Some(text);
            self.status = Some(("Press the second key… Escape cancels.".into(), Instant::now()));
            ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))));
            return true;
        }
        let full = match self.key_capture_first.take() {
            Some(first) => format!("{first}, {text}"),
            None => text,
        };
        self.save_shortcut(id, full);
        ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))));
        true
    }

    /// Two-step shortcuts saved in Preferences: ("Ctrl+K", second key, command).
    fn chord_overrides(&self) -> Vec<(KeyboardShortcut, KeyboardShortcut, String)> {
        self.s
            .key_overrides
            .iter()
            .filter_map(|(k, id)| {
                let (a, b) = userkeys::parse_pair(k)?;
                Some((a, b, id.clone()))
            })
            .collect()
    }

    pub(super) fn shortcuts(&mut self, ctx: &egui::Context) {
        let sc = |m: Modifiers, k: Key| KeyboardShortcut::new(m, k);
        let n = Modifiers::NONE;
        let c = Modifiers::COMMAND;
        let s = Modifiers::SHIFT;
        let a = Modifiers::ALT;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        let as_ = Modifiers::ALT | Modifiers::SHIFT;
        let cas = Modifiers::COMMAND | Modifiers::ALT | Modifiers::SHIFT;
        // With Shift held, Windows reports the shifted symbol as the key ("!" for Shift+1,
        // "?" for Shift+/ …). The shortcuts are written the way the original's key map writes
        // them (Alt+Shift+1, Ctrl+Shift+/), so turn those symbols back into the plain keys.
        ctx.input_mut(|i| {
            for e in i.events.iter_mut() {
                if let egui::Event::Key { key, modifiers, .. } = e {
                    if modifiers.shift {
                        *key = match *key {
                            Key::Exclamationmark => Key::Num1,
                            Key::Questionmark => Key::Slash,
                            Key::Plus => Key::Equals,
                            Key::OpenCurlyBracket => Key::OpenBracket,
                            Key::CloseCurlyBracket => Key::CloseBracket,
                            Key::Colon => Key::Semicolon,
                            Key::Pipe => Key::Backslash,
                            other => other,
                        };
                    }
                }
            }
        });
        self.soft_track();
        self.reload_user_keys();
        self.reload_user_prefs();
        if self.capture_shortcut(ctx) {
            return;
        }
        let editor_focused = self.editor_focus_id().map(|id| ctx.memory(|m| m.has_focus(id))).unwrap_or(false);

        let mut hits: Vec<String> = Vec::new();
        let chord_custom = self.chord_overrides();
        let overridden: std::collections::HashSet<String> = self.s.key_overrides.iter().map(|(_, id)| id.clone()).collect();
        // second key of a Ctrl+J chord (Selection ▸ Tab Selection: Focus to Left / Right)
        if let Some(t) = self.chord_j {
            self.chord_j = None;
            if t.elapsed().as_secs_f32() <= 2.0 {
                let first_j = sc(c, Key::J);
                ctx.input_mut(|i| {
                    for (a, b, id) in &chord_custom {
                        if a != &first_j {
                            continue;
                        }
                        let plain = Modifiers { command: false, ctrl: false, mac_cmd: false, ..b.modifiers };
                        if i.consume_shortcut(b) || i.consume_shortcut(&sc(plain, b.logical_key)) {
                            hits.push(id.clone());
                            break;
                        }
                    }
                    if hits.is_empty() {
                        // Shift is checked first: egui treats extra Shift as a match for the plain key.
                        for (m, k, id) in [
                            (cs, Key::ArrowLeft, "tabs_select_left"),
                            (cs, Key::ArrowRight, "tabs_select_right"),
                            (c, Key::PageUp, "focus_left"),
                            (c, Key::PageDown, "focus_right"),
                            (c, Key::ArrowUp, "tabs_unselect_others"),
                            (c, Key::ArrowLeft, "tabs_unselect_left"),
                            (c, Key::ArrowRight, "tabs_unselect_right"),
                        ] {
                            if overridden.contains(id) {
                                continue;
                            }
                            let plain = Modifiers { command: false, ctrl: false, mac_cmd: false, ..m };
                            if i.consume_shortcut(&sc(m, k)) || i.consume_shortcut(&sc(plain, k)) {
                                hits.push(id.to_string());
                                break;
                            }
                        }
                    }
                });
            }
        }
        // second key of a Ctrl+K chord (most specific first; Ctrl may stay held or not)
        if let Some(t) = self.chord_k {
            if t.elapsed().as_secs_f32() > 2.0 {
                self.chord_k = None;
            } else {
                let chord: &[(Modifiers, Key, &str)] = &[
                    (cs, Key::ArrowUp, "new_group"),
                    (cs, Key::ArrowRight, "move_group_next"),
                    (cs, Key::ArrowLeft, "move_group_prev"),
                    (cs, Key::Z, "revert_mod"),
                    (c, Key::ArrowUp, "move_new_group"),
                    (c, Key::ArrowDown, "close_group"),
                    (c, Key::ArrowRight, "focus_group_next"),
                    (c, Key::ArrowLeft, "focus_group_prev"),
                    (c, Key::CloseBracket, "reindent"),
                    (c, Key::Slash, "toggle_diff"),
                    (c, Key::Semicolon, "toggle_diff"),
                    (c, Key::J, "unfold_all"),
                    (c, Key::T, "fold_tag"),
                    (c, Key::Num0, "unfold_all"),
                    (c, Key::Num1, "fold_level:1"),
                    (c, Key::Num2, "fold_level:2"),
                    (c, Key::Num3, "fold_level:3"),
                    (c, Key::Num4, "fold_level:4"),
                    (c, Key::Num5, "fold_level:5"),
                    (c, Key::Num6, "fold_level:6"),
                    (c, Key::Num7, "fold_level:7"),
                    (c, Key::Num8, "fold_level:8"),
                    (c, Key::Num9, "fold_level:9"),
                    (c, Key::Backspace, "del_to_start"),
                    (c, Key::B, "toggle_sidebar"),
                    (c, Key::U, "upper"),
                    (c, Key::L, "lower"),
                    (c, Key::K, "del_to_end"),
                    (c, Key::Space, "set_mark"),
                    (c, Key::A, "select_to_mark"),
                    (c, Key::W, "delete_to_mark"),
                    (c, Key::X, "swap_with_mark"),
                    (c, Key::G, "clear_mark"),
                    (c, Key::Y, "yank"),
                    (c, Key::C, "scroll_to_sel"),
                    (c, Key::Z, "revert_mod"),
                    (c, Key::V, "paste_history"),
                    (c, Key::D, "quick_skip_next"),
                ];
                let first_k = sc(c, Key::K);
                ctx.input_mut(|i| {
                    for (a, b, id) in &chord_custom {
                        if a != &first_k || self.chord_k.is_none() {
                            continue;
                        }
                        let plain = Modifiers { command: false, ctrl: false, mac_cmd: false, ..b.modifiers };
                        if i.consume_shortcut(b) || i.consume_shortcut(&sc(plain, b.logical_key)) {
                            hits.push(id.clone());
                            self.chord_k = None;
                            break;
                        }
                    }
                    for (m, k, id) in chord {
                        if self.chord_k.is_none() || overridden.contains(*id) {
                            continue;
                        }
                        let plain = Modifiers { command: false, ctrl: false, mac_cmd: false, ..*m };
                        if i.consume_shortcut(&sc(*m, *k)) || i.consume_shortcut(&sc(plain, *k)) {
                            hits.push(id.to_string());
                            self.chord_k = None;
                            break;
                        }
                    }
                    // any other key press ends the chord
                    if self.chord_k.is_some() && i.events.iter().any(|e| matches!(e, egui::Event::Key { pressed: true, key, .. } if *key != Key::K)) {
                        self.chord_k = None;
                    }
                });
            }
        }

        let user: Vec<(KeyboardShortcut, String)> = self.user_keys.clone();
        let local: Vec<(Option<KeyboardShortcut>, String)> = self
            .s
            .key_overrides
            .iter()
            .map(|(k, id)| (if k.is_empty() { None } else { userkeys::parse_shortcut(k) }, id.clone()))
            .collect();
        let mut list: Vec<(KeyboardShortcut, &str)> = vec![
            // File
            (sc(cs, Key::P), "palette_cmd"),
            (sc(cs, Key::S), "save_as"),
            (sc(cs, Key::N), "new_window"),
            (sc(cs, Key::W), "close_window"),
            (sc(c, Key::N), "new"),
            (sc(c, Key::O), "open"),
            (sc(c, Key::S), "save"),
            (sc(c, Key::W), "close"),
            // Edit
            (sc(cs, Key::V), "paste_indent"),
            (sc(c, Key::CloseBracket), "indent"),
            (sc(c, Key::OpenBracket), "unindent"),
            (sc(cs, Key::ArrowUp), "swap_up"),
            (sc(cs, Key::ArrowDown), "swap_down"),
            (sc(cs, Key::D), "dup_line"),
            (sc(cs, Key::K), "del_line"),
            (sc(cs, Key::J), "join_lines"),
            (sc(cs, Key::Slash), "block_comment"),
            (sc(cs, Key::Questionmark), "block_comment"),
            (sc(c, Key::Slash), "comment"),
            (sc(cs, Key::Enter), "line_before"),
            (sc(c, Key::Enter), "line_after"),
            (sc(c, Key::Delete), "del_word_fwd"),
            (sc(c, Key::T), "transpose"),
            (sc(a, Key::Period), "close_tag"),
            (sc(cs, Key::A), "expand_tag"),
            (sc(as_, Key::W), "wrap_tag"),
            (sc(a, Key::Q), "wrap_at:0"),
            (sc(c, Key::Space), "complete"),
            (sc(c, Key::F9), "sort_case"),
            (sc(cs, Key::F6), "prev_misspelling"),
            (sc(n, Key::F9), "sort_lines"),
            (sc(c, Key::F6), "next_misspelling"),
            (sc(n, Key::F6), "toggle_spell"),
            // Selection
            (sc(cs, Key::Space), "expand_scope"),
            (sc(a, Key::L), "expand_line_up"),
            (sc(c, Key::L), "expand_line"),
            (sc(c, Key::D), "quick_add_next"),
            (sc(cs, Key::M), "expand_brackets"),
            (sc(cs, Key::L), "split_lines"),
            (sc(Modifiers::COMMAND | Modifiers::ALT, Key::ArrowUp), "add_line_prev"),
            (sc(Modifiers::COMMAND | Modifiers::ALT, Key::ArrowDown), "add_line_next"),
            // the person's own Sublime keymap (shift+alt+up / shift+alt+down → select_lines)
            (sc(as_, Key::ArrowUp), "add_line_prev"),
            (sc(as_, Key::ArrowDown), "add_line_next"),
            (sc(a, Key::F3), "find_all_under"),
            (sc(a, Key::F2), "select_all_bookmarks"),
            (sc(cs, Key::T), "reopen_closed"),
            (sc(n, Key::F7), "build"),
            (sc(c, Key::F4), "close"),
            (sc(as_, Key::O), "switch_header"),
            (sc(cs, Key::Backspace), "del_to_start"),
            (sc(cs, Key::Delete), "del_to_end"),
            (sc(c, Key::Semicolon), "goto_words"),
            (sc(cs, Key::I), "find"),
            (sc(cs, Key::F3), "quick_find_prev"),
            // Find
            (sc(cs, Key::F), "find_in_files"),
            (sc(cs, Key::H), "replace_next"),
            (sc(cs, Key::E), "use_sel_replace"),
            (sc(c, Key::F), "find"),
            (sc(c, Key::I), "find"),
            (sc(c, Key::H), "replace"),
            (sc(c, Key::E), "use_sel_find"),
            (sc(c, Key::F3), "quick_find"),
            (sc(s, Key::F3), "find_prev"),
            (sc(n, Key::F3), "find_next"),
            (sc(s, Key::F4), "prev_result"),
            (sc(n, Key::F4), "next_result"),
            // View
            (sc(c, Key::Backtick), "console"),
            (sc(s, Key::F11), "distraction_free"),
            (sc(n, Key::F11), "fullscreen"),
            // Goto
            (sc(cs, Key::R), "goto_symbol_project"),
            (sc(c, Key::R), "goto_symbol"),
            (sc(c, Key::P), "goto_anything"),
            (sc(c, Key::G), "goto_line"),
            (sc(s, Key::F12), "goto_reference"),
            (sc(n, Key::F12), "goto_def"),
            (sc(as_, Key::Minus), "jump_forward"),
            (sc(a, Key::Minus), "jump_back"),
            (sc(c, Key::PageDown), "next_tab"),
            (sc(c, Key::PageUp), "prev_tab"),
            (sc(cs, Key::Tab), "prev_in_stack"),
            (sc(c, Key::Tab), "next_in_stack"),
            (sc(a, Key::O), "switch_header"),
            (sc(c, Key::ArrowUp), "scroll_up"),
            (sc(c, Key::ArrowDown), "scroll_down"),
            (sc(cs, Key::F2), "clear_bookmarks"),
            (sc(c, Key::F2), "toggle_bookmark"),
            (sc(s, Key::F2), "prev_bookmark"),
            (sc(n, Key::F2), "next_bookmark"),
            (sc(c, Key::M), "matching_bracket"),
            // Tools
            (sc(cs, Key::B), "build_with"),
            (sc(c, Key::B), "build"),
            (sc(c, Key::Pause), "cancel_build"),
            (sc(cs, Key::Q), "play_macro"),
            (sc(c, Key::Q), "record_macro"),
            (sc(cas, Key::P), "scope_name"),
            (sc(as_, Key::P), "switch_project"),
            (sc(s, Key::Escape), "show_build"),
            (sc(c, Key::Period), "next_mod"),
            (sc(c, Key::Comma), "prev_mod"),
            // split panes
            (sc(as_, Key::Num1), "layout:1:1"),
            (sc(as_, Key::Num2), "layout:2:2"),
            (sc(as_, Key::Num3), "layout:3:3"),
            (sc(as_, Key::Num4), "layout:4:4"),
            (sc(as_, Key::Num5), "layout:4:2"),
            (sc(as_, Key::Num8), "layout:2:1"),
            (sc(as_, Key::Num9), "layout:3:1"),
            (sc(cs, Key::Num1), "move_group:1"),
            (sc(cs, Key::Num2), "move_group:2"),
            (sc(cs, Key::Num3), "move_group:3"),
            (sc(cs, Key::Num4), "move_group:4"),
            (sc(c, Key::Num1), "focus_group:1"),
            (sc(c, Key::Num2), "focus_group:2"),
            (sc(c, Key::Num3), "focus_group:3"),
            (sc(c, Key::Num4), "focus_group:4"),
            // Preferences
            (sc(c, Key::Equals), "zoom_in"),
            (sc(c, Key::Plus), "zoom_in"),
            (sc(c, Key::Minus), "zoom_out"),
            (sc(c, Key::Num0), "focus_side_bar"),
            (sc(c, Key::Num5), "focus_group:5"),
            (sc(c, Key::Num6), "focus_group:6"),
            (sc(c, Key::Num7), "focus_group:7"),
            (sc(c, Key::Num8), "focus_group:8"),
            (sc(c, Key::Num9), "focus_group:9"),
            (sc(cs, Key::Num5), "move_group:5"),
            (sc(cs, Key::Num6), "move_group:6"),
            (sc(cs, Key::Num7), "move_group:7"),
            (sc(cs, Key::Num8), "move_group:8"),
            (sc(cs, Key::Num9), "move_group:9"),
            (sc(c, Key::U), "soft_undo"),
            (sc(cs, Key::U), "soft_redo"),
            (sc(cs, Key::OpenBracket), "fold"),
            (sc(cs, Key::C), "insert_color"),
            (sc(c, Key::Comma), "settings"),
            (sc(cs, Key::Comma), "key_bindings"),
            (sc(cs, Key::CloseBracket), "unfold"),
            (sc(n, Key::Insert), "na:Overwrite mode"),
        ];
        // the person's own Sublime key bindings win over the defaults
        for (k, id) in &user {
            list.retain(|(s, _)| s != k);
            list.push((*k, id.as_str()));
        }
        // changes made in Preferences win over both
        for (k, id) in &local {
            list.retain(|(_, cmd)| *cmd != id.as_str());
            if let Some(k) = k {
                list.retain(|(s, _)| s != k);
                list.push((*k, id.as_str()));
            }
        }
        // egui ignores extra Shift / Alt when matching, so the most specific shortcut goes first
        list.sort_by_key(|(k, _)| std::cmp::Reverse(k.modifiers.alt as u8 + k.modifiers.shift as u8 + k.modifiers.command as u8));
        let tabs_keys = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8];
        let mut tab_hit = None;
        let mut alt9 = false;
        let find_focus = self.find.open && !editor_focused && self.palette.is_none();
        let mut start_chord = false;
        let mut escape = false;
        let mut tab_key: Option<bool> = None; // Some(shift)
        let mut enter_key = false;
        if editor_focused && self.has_multi() {
            self.multi_keys(ctx);
        }
        // Auto-pair (auto_match_enabled): handled before the text box sees the characters
        if editor_focused && self.s.auto_match {
            let typed: Vec<String> = ctx.input(|i| i.events.iter().filter_map(|e| if let egui::Event::Text(t) = e { Some(t.clone()) } else { None }).collect());
            for t in typed {
                let mut it = t.chars();
                let (Some(ch), None) = (it.next(), it.next()) else { continue };
                if !"\"'()[]{}".contains(ch) {
                    continue;
                }
                let (lo, hi) = self.sel();
                let op = self.docs.get(self.active).and_then(|d| crate::textops::auto_pair(&d.text, lo, hi, ch));
                if let Some(o) = op {
                    ctx.input_mut(|i| {
                        if let Some(pos) = i.events.iter().position(|e| matches!(e, egui::Event::Text(x) if *x == t)) {
                            i.events.remove(pos);
                        }
                    });
                    self.edit_active(move |_, _, _| Some(o));
                    break;
                }
            }
        }
        let pair_bs = if editor_focused && self.s.auto_match {
            let (lo, hi) = self.sel();
            self.docs.get(self.active).and_then(|d| crate::textops::pair_backspace(&d.text, lo, hi))
        } else {
            None
        };
        let mut pair_bs_hit = false;
        let mut del_word_back = false;
        let mut start_chord_j = false;
        let mut suggest_move: Option<i32> = None;
        let mut word_mv: Option<(bool, bool)> = None;
        let mut page_mv: Option<(bool, bool)> = None;
        ctx.input_mut(|i| {
            for (sh, id) in &list {
                if i.consume_shortcut(sh) {
                    hits.push(id.to_string());
                }
            }
            if i.consume_shortcut(&sc(c, Key::K)) {
                start_chord = true;
            }
            if i.consume_shortcut(&sc(c, Key::J)) {
                start_chord_j = true;
            }
            if i.consume_shortcut(&sc(a, Key::Num9)) {
                alt9 = true;
            }
            // find panel: Alt+C / R / W toggles, Alt+Enter finds all
            if find_focus {
                if i.consume_shortcut(&sc(Modifiers::COMMAND | Modifiers::ALT, Key::Enter)) {
                    hits.push("replace_all_panel".into());
                }
                if i.consume_shortcut(&sc(a, Key::Enter)) {
                    hits.push("find_all".into());
                }
                if i.consume_shortcut(&sc(a, Key::C)) {
                    hits.push("toggle_case".into());
                }
                if i.consume_shortcut(&sc(a, Key::R)) {
                    hits.push("toggle_regex".into());
                }
                if i.consume_shortcut(&sc(a, Key::W)) {
                    hits.push("toggle_whole".into());
                }
            }
            // Alt+1…Alt+8 (after the Alt+Shift layout keys, which must win)
            for (k, key) in tabs_keys.iter().enumerate() {
                if i.consume_shortcut(&sc(a, *key)) {
                    tab_hit = Some(k + 1);
                }
            }
            if pair_bs.is_some() && i.consume_key(n, Key::Backspace) {
                pair_bs_hit = true;
            }
            if editor_focused && self.suggest.is_some() {
                if i.consume_key(n, Key::ArrowDown) {
                    suggest_move = Some(1);
                } else if i.consume_key(n, Key::ArrowUp) {
                    suggest_move = Some(-1);
                }
            }
            if editor_focused && !self.has_multi() {
                for (key, fwd) in [(Key::ArrowLeft, false), (Key::ArrowRight, true)] {
                    if i.consume_shortcut(&sc(cs, key)) {
                        word_mv = Some((fwd, true));
                    } else if i.consume_shortcut(&sc(c, key)) {
                        word_mv = Some((fwd, false));
                    }
                }
            }
            if editor_focused {
                if i.consume_shortcut(&sc(c, Key::Backspace)) {
                    del_word_back = true;
                }
                if i.consume_shortcut(&sc(n, Key::Enter)) || i.consume_shortcut(&sc(s, Key::Enter)) {
                    enter_key = true;
                }
                for (key, down) in [(Key::PageDown, true), (Key::PageUp, false)] {
                    if i.consume_shortcut(&sc(s, key)) {
                        page_mv = Some((down, true));
                    } else if i.consume_key(n, key) {
                        page_mv = Some((down, false));
                    }
                }
                if i.consume_shortcut(&sc(s, Key::Tab)) {
                    tab_key = Some(true);
                } else if i.consume_shortcut(&sc(n, Key::Tab)) {
                    tab_key = Some(false);
                }
            }
            if i.consume_key(n, Key::Escape) {
                escape = true;
            }
        });
        if start_chord_j {
            self.chord_j = Some(Instant::now());
        }
        if start_chord {
            self.chord_k = Some(Instant::now());
            self.log("Ctrl+K was pressed, waiting for the second key…");
        }
        if let Some(t) = tab_hit {
            hits.push(format!("tab:{t}"));
        }
        if alt9 {
            hits.push("tab_last".into());
        }
        if del_word_back {
            hits.push("del_word_back".into());
        }
        if let Some((down, ext)) = page_mv {
            self.page_move(down, ext);
        }
        if let Some((fwd, ext)) = word_mv {
            self.word_move(if fwd { crate::multi::Move::WordRight } else { crate::multi::Move::WordLeft }, ext);
        }
        if pair_bs_hit {
            if let Some(o) = pair_bs {
                self.edit_active(move |_, _, _| Some(o));
            }
        }
        if let Some(dir) = suggest_move {
            self.move_suggest(dir);
        }
        if enter_key && self.suggest.is_some() {
            self.accept_suggest();
        } else if enter_key {
            let unit = if self.s.translate_tabs { " ".repeat(self.s.tab_size.max(1)) } else { "\t".to_string() };
            self.edit_active(|t, lo, hi| Some(crate::textops::newline(t, lo, hi, &unit, true)));
        }
        if let Some(shift) = tab_key {
            if !shift && self.suggest.is_some() {
                self.accept_suggest();
            } else {
                self.tab_key(shift);
            }
        }
        if escape {
            if self.suggest.is_some() {
                self.suggest = None;
            } else if self.palette.is_some() {
                self.palette = None;
            } else if self.color_edit.is_some() {
                self.color_edit = None;
            } else if self.scope_popup.is_some() {
                self.scope_popup = None;
            } else if self.find.open {
                self.find.open = false;
                self.fif.open = false;
            } else if self.panel.is_some() {
                self.panel = None;
            } else {
                self.run("single_selection");
            }
            self.hover_popup = None;
            if let Some(d) = self.docs.get_mut(self.active) {
                d.view.focus = true;
            }
        }
        for h in hits {
            self.dispatch(&h, ctx);
        }

        // Copy / Cut with nothing selected act on the whole line (like the original),
        // and everything copied goes into Paste from History.
        if editor_focused {
            let (lo, hi) = self.sel();
            let wants: Vec<bool> = ctx.input(|i| i.events.iter().filter_map(|e| match e {
                egui::Event::Copy => Some(false),
                egui::Event::Cut => Some(true),
                _ => None,
            }).collect());
            if let Some(&cut) = wants.first() {
                if lo == hi {
                    ctx.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Copy | egui::Event::Cut)));
                    self.copy_or_cut(cut);
                } else {
                    let t = self.selected_text();
                    self.paste_history.retain(|x| x != &t);
                    self.paste_history.insert(0, t);
                    self.paste_history.truncate(15);
                }
            }
        }
    }

    /// Tab / Shift+Tab, following the original's key map (later rules win):
    /// 1. a multi-line selection is indented (Shift+Tab: unindented);
    /// 2. on an empty line with `auto_indent`, the line is reindented;
    /// 3. a snippet trigger before the cursor expands (`tab_completion`);
    /// 4. a word before the cursor is completed when there is exactly one candidate
    ///    (`commit_single`), else the completion list opens;
    /// 5. otherwise a tab (or spaces) is inserted. Shift+Tab unindents when only
    ///    whitespace precedes the cursor, else inserts a tab.
    fn tab_key(&mut self, shift: bool) {
        let tab = self.s.tab_size.max(1);
        let unit = if self.s.translate_tabs { " ".repeat(tab) } else { "\t".to_string() };
        let (lo, hi) = self.sel();
        let Some(d) = self.docs.get(self.active) else { return };
        let chars: Vec<char> = d.text.chars().collect();
        let multi = chars[lo..hi].iter().any(|c| *c == '\n');
        let ls = crate::textops::line_start(&chars, lo);
        let le = crate::textops::line_end(&chars, lo);
        let before_ws = chars[ls..lo].iter().all(|c| *c == ' ' || *c == '\t');
        if shift {
            if multi || before_ws {
                self.run("unindent");
                return;
            }
        } else if multi {
            self.run("indent");
            return;
        } else if lo == hi && ls == le {
            // empty line: reindent it from the lines above
            self.edit_active(|t, lo, _| {
                let o = crate::textops::reindent(t, lo, lo, &unit);
                let c: Vec<char> = o.text.chars().collect();
                let ls = crate::textops::line_start(&c, lo.min(c.len()));
                let p = crate::textops::line_end(&c, ls);
                Some(crate::textops::Out { text: o.text, sel: (p, p) })
            });
            return;
        } else if lo == hi && lo > 0 && (chars[lo - 1].is_alphanumeric() || chars[lo - 1] == '_') {
            let mut a = lo;
            while a > 0 && (chars[a - 1].is_alphanumeric() || chars[a - 1] == '_') {
                a -= 1;
            }
            let word: String = chars[a..lo].iter().collect();
            let name = self.syntax_name_for(d);
            let scope = highlight::syntax_by_name(&self.syntax_set, &name).map(|s| s.scope.build_string()).unwrap_or_default();
            let back = lo - a;
            if let Some(sn) = self.extras.snippets.iter().find(|s| s.trigger == word && super::palette::scope_matches(&s.scope, &scope)).cloned() {
                let (body, at) = crate::textops::expand_snippet(&sn.content);
                self.edit_active(|t, lo, hi| {
                    let c: Vec<char> = t.chars().collect();
                    let a = lo - back;
                    let mut out: String = c[..a].iter().collect();
                    out.push_str(&body);
                    out.extend(c[hi..].iter());
                    let p = a + at;
                    Some(crate::textops::Out { text: out, sel: (p, p) })
                });
                return;
            }
            // words already in the file that continue what was typed
            let pl = word.to_lowercase();
            let mut seen = HashSet::new();
            let cands: Vec<String> = d
                .text
                .split(|ch: char| !(ch.is_alphanumeric() || ch == '_'))
                .filter(|w| w.chars().count() > word.chars().count() && w.to_lowercase().starts_with(&pl) && seen.insert(w.to_string()))
                .map(String::from)
                .collect();
            if cands.len() == 1 {
                let w = cands[0].clone();
                self.edit_active(|t, lo, hi| {
                    let c: Vec<char> = t.chars().collect();
                    let a = lo - back;
                    let mut out: String = c[..a].iter().collect();
                    out.push_str(&w);
                    out.extend(c[hi..].iter());
                    let p = a + w.chars().count();
                    Some(crate::textops::Out { text: out, sel: (p, p) })
                });
                return;
            } else if cands.len() > 1 {
                self.open_palette(PaletteMode::Complete);
                return;
            }
        }
        let mut vcol = 0usize;
        for c in &chars[ls..lo] {
            vcol += if *c == '\t' { tab - vcol % tab } else { 1 };
        }
        let ins = if self.s.translate_tabs { " ".repeat(tab - vcol % tab) } else { "\t".to_string() };
        self.edit_active(|t, lo, hi| {
            let c: Vec<char> = t.chars().collect();
            let mut out: String = c[..lo].iter().collect();
            out.push_str(&ins);
            out.extend(c[hi..].iter());
            let p = lo + ins.chars().count();
            Some(crate::textops::Out { text: out, sel: (p, p) })
        });
    }

    /// Find / Replace / Find in Files bar.
    pub(super) fn find_bar(&mut self, ui: &mut egui::Ui) {
        let mut next = false;
        let mut prev = false;
        let mut rep_one = false;
        let mut rep_all = false;
        let mut in_files = false;
        let p = self.pal;
        ui.horizontal(|ui| {
            ui.add_space(8.0);
            ui.toggle_value(&mut self.find.regex, ".*").on_hover_text("Regular expression");
            ui.toggle_value(&mut self.find.case, "Aa").on_hover_text("Case sensitive");
            ui.toggle_value(&mut self.find.whole, "\"ab\"").on_hover_text("Whole word");
            ui.toggle_value(&mut self.find.wrap, "↺").on_hover_text("Wrap around");
            let mut in_sel = self.find.in_sel.is_some();
            if ui.toggle_value(&mut in_sel, "▭").on_hover_text("In selection").changed() {
                let (lo, hi) = self.sel();
                self.find.in_sel = if in_sel && lo != hi { Some((lo, hi)) } else { None };
            }
            ui.toggle_value(&mut self.find.highlight, "▤").on_hover_text("Highlight matches");
            ui.label(RichText::new(if self.fif.open { "Find in files:" } else { "Find:" }).color(p.muted));
            let r = ui.add(egui::TextEdit::singleline(&mut self.find.query).hint_text("Find").desired_width(240.0));
            if self.find.focus {
                r.request_focus();
                self.find.focus = false;
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                if self.fif.open {
                    in_files = true;
                } else if ui.input(|i| i.modifiers.shift) {
                    prev = true
                } else {
                    next = true
                }
                r.request_focus();
            }
            if self.fif.open {
                ui.label(RichText::new("Where:").color(p.muted));
                ui.add(egui::TextEdit::singleline(&mut self.fif.where_).hint_text("<open folders>, or folders separated by commas").desired_width(220.0));
                if ui.small_button("…").on_hover_text("Pick a folder").clicked() {
                    if let Some(f) = rfd::FileDialog::new().pick_folder() {
                        self.fif.where_ = f.display().to_string();
                    }
                }
                if ui.button("Find").clicked() {
                    in_files = true;
                }
                if ui.small_button("This file only").clicked() {
                    self.fif.open = false;
                }
            } else {
                if ui.button("Find").clicked() {
                    next = true;
                }
                if ui.button("Find Prev").clicked() {
                    prev = true;
                }
                if self.find.replace_open {
                    ui.add(egui::TextEdit::singleline(&mut self.find.replace).hint_text("Replace").desired_width(180.0));
                    if ui.button("Replace").clicked() {
                        rep_one = true;
                    }
                    if ui.button("Replace All").clicked() {
                        rep_all = true;
                    }
                } else if ui.small_button("⇄").on_hover_text("Show replace").clicked() {
                    self.find.replace_open = true;
                }
                if ui.small_button("In files…").on_hover_text("Find in Files (Ctrl+Shift+F)").clicked() {
                    self.fif.open = true;
                    if self.fif.where_.is_empty() {
                        self.fif.where_ = "<open folders>".into();
                    }
                }
                if let Some(d) = self.docs.get(self.active) {
                    if !self.find.query.is_empty() {
                        let n = self.find_all(&d.text).len();
                        ui.weak(if n == 0 { "No results".to_string() } else { format!("{n} matches") });
                    }
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✕").clicked() {
                    self.find.open = false;
                    self.fif.open = false;
                }
            });
        });
        if in_files {
            self.start_find_in_files();
        }
        if rep_all {
            self.replace_all();
        } else if rep_one {
            self.replace_step();
        } else if next {
            self.find_step(true);
        } else if prev {
            self.find_step(false);
        }
    }

    /// The bottom panel: Problems, Find Results, Build Results, Console.
    pub(super) fn bottom_panel(&mut self, ui: &mut egui::Ui) {
        let p = self.pal;
        let mut close = false;
        ui.horizontal(|ui| {
            for (k, label) in [(BottomPanel::Problems, "Problems"), (BottomPanel::FindResults, "Find Results"), (BottomPanel::Build, "Build Results"), (BottomPanel::Console, "Console")] {
                if ui.selectable_label(self.panel == Some(k), label).clicked() {
                    self.panel = Some(k);
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("✕").clicked() {
                    close = true;
                }
                if self.panel == Some(BottomPanel::Build) && self.build.running.load(std::sync::atomic::Ordering::Relaxed) {
                    if ui.small_button("Cancel Build").clicked() {
                        self.run("cancel_build");
                    }
                    ui.spinner();
                }
                if self.panel == Some(BottomPanel::FindResults) && self.fif.rx.is_some() {
                    if ui.small_button("Cancel").clicked() {
                        self.run("cancel_fif");
                    }
                    ui.spinner();
                }
            });
        });
        ui.separator();
        let mono = FontId::monospace(self.s.theme.editor_font_size * 0.9);
        match self.panel {
            Some(BottomPanel::Problems) => self.problems_panel(ui),
            Some(BottomPanel::FindResults) => {
                // The original's Find Results text: a "Searching…" header, then per file
                // `path:` followed by ` %4d: line` rows (sub_140068eaa), then the summary.
                let mut rows: Vec<(Option<usize>, String, u8)> = Vec::new(); // (hit, text, 0 plain / 1 file / 2 hit)
                if self.fif.header.is_empty() && self.fif.hits.is_empty() {
                    rows.push((None, "No find results yet".into(), 0));
                } else {
                    rows.push((None, self.fif.header.clone(), 0));
                    rows.push((None, String::new(), 0));
                }
                let mut last: Option<&PathBuf> = None;
                for (i, h) in self.fif.hits.iter().enumerate() {
                    if last != Some(&h.path) {
                        if last.is_some() {
                            rows.push((None, String::new(), 0));
                        }
                        rows.push((None, format!("{}:", h.path.display()), 1));
                        last = Some(&h.path);
                    }
                    rows.push((Some(i), format!(" {:>4}: {}", h.line + 1, h.text.trim_end()), 2));
                }
                if self.fif.rx.is_none() && !self.fif.footer.is_empty() {
                    rows.push((None, String::new(), 0));
                    for l in self.fif.footer.lines() {
                        rows.push((None, l.to_string(), 0));
                    }
                }
                let mut open: Option<usize> = None;
                egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, 18.0, rows.len(), |ui, range| {
                    for k in range {
                        let (hit, text, kind) = &rows[k];
                        match kind {
                            1 => {
                                ui.label(RichText::new(text).font(mono.clone()).color(p.accent));
                            }
                            2 => {
                                let sel = self.fif.cur == *hit;
                                if ui.add(egui::Button::selectable(sel, RichText::new(text).font(mono.clone())).frame_when_inactive(false)).clicked() {
                                    open = *hit;
                                }
                            }
                            _ => {
                                ui.label(RichText::new(text).font(mono.clone()).color(p.fg));
                            }
                        }
                    }
                });
                if let Some(i) = open {
                    self.fif.cur = Some(i);
                    let h = self.fif.hits[i].clone();
                    self.open_hit(h);
                }
            }
            Some(BottomPanel::Build) => {
                let lines = self.build.output.lock().unwrap().clone();
                let results = self.build_results();
                let re = fancy_regex::Regex::new(&self.build.regex).ok().filter(|_| !self.build.regex.is_empty());
                let mut jump = None;
                egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                    for l in &lines {
                        let is_hit = re.as_ref().map(|r| r.is_match(l).unwrap_or(false)).unwrap_or(false);
                        let col = if l.starts_with('[') { p.muted } else if is_hit { p.accent } else if l.to_lowercase().contains("error") { Color32::from_rgb(0xf0, 0x5d, 0x5d) } else { p.fg };
                        let r = ui.add(egui::Label::new(RichText::new(l).font(mono.clone()).color(col)).sense(egui::Sense::click()));
                        if is_hit && r.clicked() {
                            jump = results.iter().position(|x| re.as_ref().and_then(|re| re.captures(l).ok().flatten()).and_then(|c| c.get(1)).map(|m| x.0.ends_with(m.as_str()) || x.0 == PathBuf::from(m.as_str())).unwrap_or(false));
                        }
                    }
                });
                if let Some(i) = jump {
                    self.build.cur = Some(i);
                    let (p, line, col, _) = results[i].clone();
                    self.open_hit(features::Hit { path: p, line: line.saturating_sub(1), col: col.saturating_sub(1), len: 0, text: String::new() });
                }
            }
            Some(BottomPanel::Console) => {
                egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                    for l in &self.console {
                        ui.label(RichText::new(l).font(mono.clone()).color(p.fg));
                    }
                    for c in self.clients.values() {
                        for l in &c.log {
                            ui.label(RichText::new(format!("[{}] {l}", c.name)).font(mono.clone()).color(p.muted));
                        }
                    }
                });
            }
            None => {}
        }
        if close {
            self.panel = None;
        }
    }
}
