//! Multiple cursors: key handling, commands and the glue to the editor view.

use super::*;
use crate::multi::{self, Edit, Move, Sel};

/// Like consume_key, but Alt / Ctrl / Shift must match exactly: Alt+Shift+Down is not Shift+Down.
fn consume_exact(i: &mut egui::InputState, m: Modifiers, k: Key) -> bool {
    let pos = i.events.iter().position(|e| matches!(e, egui::Event::Key { key, pressed: true, modifiers, .. } if *key == k && modifiers.matches_exact(m)));
    match pos {
        Some(p) => {
            i.events.remove(p);
            true
        }
        None => false,
    }
}

impl App {
    /// Every selection of the active file: the extra ones plus the editor's own cursor.
    pub(super) fn all_sels(&self) -> Vec<Sel> {
        let Some(d) = self.docs.get(self.active) else { return Vec::new() };
        let (head, anchor) = d.view.cursor.unwrap_or((0, 0));
        let mut v = d.view.extra.clone();
        v.push(Sel { a: anchor, h: head });
        multi::normalize(v)
    }

    /// Make `sels` the selections of the active file; the last one becomes the editor's cursor.
    pub(super) fn set_sels(&mut self, sels: Vec<Sel>) {
        let Some(d) = self.docs.get_mut(self.active) else { return };
        let sels = multi::normalize(sels);
        let Some(primary) = sels.last().copied() else { return };
        d.view.extra = sels[..sels.len() - 1].to_vec();
        d.view.select = Some((primary.a, primary.h));
        d.view.extra_hash = hash_text(&d.text);
        d.view.focus = true;
    }

    pub(super) fn has_multi(&self) -> bool {
        self.docs.get(self.active).map(|d| !d.view.extra.is_empty()).unwrap_or(false)
    }

    fn multi_edit(&mut self, e: Edit) {
        let sels = self.all_sels();
        let Some(d) = self.docs.get_mut(self.active) else { return };
        let (out, new) = multi::edit(&d.text, &sels, &e);
        d.text = out;
        self.set_sels(new);
    }

    /// Page Down / Page Up: the caret moves by the number of visible lines minus one and the view stays where it is
    /// (it only follows when the caret leaves it), as measured in the original.
    pub(super) fn page_move(&mut self, down: bool, extend: bool) {
        let Some(d) = self.docs.get(self.active) else { return };
        let lines = ((d.view.view_h / d.view.line_h.max(1.0)).floor() as usize).saturating_sub(1).max(1);
        let sels = self.all_sels();
        let new = multi::page_sels(&d.text, &sels, lines, down, extend);
        self.set_sels(new);
        if let Some(d) = self.docs.get_mut(self.active) {
            d.view.quiet_select = true;
        }
    }

    /// Ctrl+Left / Ctrl+Right with one cursor, using the original's stop rules.
    pub(super) fn word_move(&mut self, mv: Move, extend: bool) {
        self.multi_move(mv, extend);
    }

    fn multi_move(&mut self, mv: Move, extend: bool) {
        let sels = self.all_sels();
        let Some(d) = self.docs.get(self.active) else { return };
        let new = multi::move_sels(&d.text, &sels, mv, extend);
        self.set_sels(new);
    }

    /// Keys while several cursors are active: typing, deleting, moving, copy / cut / paste.
    pub(super) fn multi_keys(&mut self, ctx: &egui::Context) {
        let mut typed = String::new();
        let (mut copy, mut cut) = (false, false);
        let mut paste: Option<String> = None;
        let mut edits: Vec<Edit> = Vec::new();
        let mut moves: Vec<(Move, bool)> = Vec::new();
        let n = Modifiers::NONE;
        let c = Modifiers::COMMAND;
        let s = Modifiers::SHIFT;
        let cs = Modifiers::COMMAND | Modifiers::SHIFT;
        ctx.input_mut(|i| {
            i.events.retain(|e| match e {
                egui::Event::Text(t) => {
                    typed.push_str(t);
                    false
                }
                egui::Event::Copy => {
                    copy = true;
                    false
                }
                egui::Event::Cut => {
                    cut = true;
                    false
                }
                egui::Event::Paste(p) => {
                    paste = Some(p.clone());
                    false
                }
                _ => true,
            });
            if consume_exact(i, c, Key::Backspace) {
                edits.push(Edit::WordBackspace);
            } else if consume_exact(i, n, Key::Backspace) {
                edits.push(Edit::Backspace);
            }
            if consume_exact(i, c, Key::Delete) {
                edits.push(Edit::WordDelete);
            } else if consume_exact(i, n, Key::Delete) {
                edits.push(Edit::Delete);
            }
            if consume_exact(i, n, Key::Enter) {
                edits.push(Edit::Newline);
            }
            if consume_exact(i, n, Key::Tab) {
                edits.push(Edit::Type("\t".into()));
            }
            for (key, plain, ctrl) in [
                (Key::ArrowLeft, Move::Left, Some(Move::WordLeft)),
                (Key::ArrowRight, Move::Right, Some(Move::WordRight)),
                (Key::ArrowUp, Move::Up, None),
                (Key::ArrowDown, Move::Down, None),
                (Key::Home, Move::Home, Some(Move::DocStart)),
                (Key::End, Move::End, Some(Move::DocEnd)),
            ] {
                if let Some(cm) = ctrl {
                    if consume_exact(i, cs, key) {
                        moves.push((cm, true));
                    } else if consume_exact(i, c, key) {
                        moves.push((cm, false));
                    }
                }
                if consume_exact(i, s, key) {
                    moves.push((plain, true));
                } else if consume_exact(i, n, key) {
                    moves.push((plain, false));
                }
            }
        });
        if !typed.is_empty() {
            self.multi_edit(Edit::Type(typed));
        }
        if copy || cut {
            let sels = self.all_sels();
            if let Some(d) = self.docs.get(self.active) {
                let chars: Vec<char> = d.text.chars().collect();
                let t = sels.iter().map(|x| chars[x.lo()..x.hi()].iter().collect::<String>()).collect::<Vec<_>>().join("\n");
                self.clipboard_set(t);
            }
            if cut {
                self.multi_edit(Edit::Backspace);
            }
        }
        if let Some(p) = paste {
            let n_sel = self.all_sels().len();
            let lines: Vec<&str> = p.trim_end_matches('\n').split('\n').collect();
            if lines.len() == n_sel {
                let sels = self.all_sels();
                if let Some(d) = self.docs.get_mut(self.active) {
                    let ranges: Vec<(usize, usize)> = sels.iter().map(|x| (x.lo(), x.hi())).collect();
                    let repl: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
                    let (out, carets) = multi::replace_all(&d.text, &ranges, &repl);
                    d.text = out;
                    self.set_sels(carets.into_iter().map(Sel::caret).collect());
                }
            } else {
                self.multi_edit(Edit::Type(p.replace("\r\n", "\n")));
            }
        }
        for e in edits {
            self.multi_edit(e);
        }
        for (mv, ext) in moves {
            self.multi_move(mv, ext);
        }
    }

    /// Commands that create or use several selections. Returns false for other ids.
    pub(super) fn run_multi(&mut self, id: &str) -> bool {
        match id {
            "split_lines" => {
                let sels = self.all_sels();
                let Some(d) = self.docs.get(self.active) else { return true };
                let new = multi::split_into_lines(&d.text, &sels);
                if new.len() == sels.len() && new == sels {
                    self.log("Select several lines first (Split into Lines)");
                } else {
                    self.set_sels(new);
                }
            }
            "add_line_prev" | "add_line_next" => {
                let sels = self.all_sels();
                let Some(d) = self.docs.get(self.active) else { return true };
                let new = multi::add_line(&d.text, &sels, id == "add_line_next");
                self.set_sels(new);
            }
            "find_all_under" => {
                let sels = self.all_sels();
                let Some(d) = self.docs.get(self.active) else { return true };
                let chars: Vec<char> = d.text.chars().collect();
                let last = sels.last().copied().unwrap_or(Sel::caret(0));
                let (needle, whole) = if last.empty() {
                    let (a, b) = crate::textops::word_at(&chars, last.lo());
                    (chars[a..b].iter().collect::<String>(), true)
                } else {
                    (chars[last.lo()..last.hi()].iter().collect::<String>(), false)
                };
                let occ = multi::occurrences(&d.text, &needle, whole);
                if occ.is_empty() {
                    return true;
                }
                self.find.query = needle;
                self.set_sels(occ.into_iter().map(|(a, b)| Sel { a, h: b }).collect());
            }
            "find_all" => {
                // Find panel: Alt+Enter selects every match
                let Some(d) = self.docs.get(self.active) else { return true };
                let ms = self.find_all(&d.text);
                if ms.is_empty() {
                    self.log(format!("Unable to find {}", self.find.query));
                    return true;
                }
                let new: Vec<Sel> = ms.iter().map(|&(a, b)| Sel { a: byte_to_char(&d.text, a), h: byte_to_char(&d.text, b) }).collect();
                self.set_sels(new);
                self.find.open = false;
            }
            "select_all_bookmarks" => {
                let Some(d) = self.docs.get(self.active) else { return true };
                let marks: Vec<usize> = d.bookmarks.clone();
                if marks.is_empty() {
                    self.log("No bookmarks");
                    return true;
                }
                let lines: Vec<usize> = d.text.split('\n').scan(0usize, |p, l| {
                    let s = *p;
                    *p += l.chars().count() + 1;
                    Some(s)
                }).collect();
                let new: Vec<Sel> = marks.iter().filter_map(|&l| lines.get(l).map(|&p| Sel::caret(p))).collect();
                self.set_sels(new);
            }
            _ if id.starts_with("perm_sel:") => {
                let sels = self.all_sels();
                if sels.len() < 2 {
                    self.log("Permute Selections needs several selections");
                    return true;
                }
                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(7);
                let Some(d) = self.docs.get_mut(self.active) else { return true };
                let (out, new) = multi::permute(&d.text, &sels, &id[9..], seed);
                d.text = out;
                self.set_sels(new);
            }
            "quick_add_next" | "quick_skip_next" => self.quick_add(id == "quick_skip_next"),
            _ => return false,
        }
        true
    }

    /// Ctrl+D: select the word, then add the next occurrence of the selected text.
    /// Ctrl+K, Ctrl+D: the same, but the latest selection is skipped (replaced).
    fn quick_add(&mut self, skip: bool) {
        let mut sels = self.all_sels();
        let Some(d) = self.docs.get(self.active) else { return };
        let chars: Vec<char> = d.text.chars().collect();
        let last = sels.last().copied().unwrap_or(Sel::caret(0));
        if last.empty() {
            let (a, b) = crate::textops::word_at(&chars, last.lo());
            if a != b {
                sels.pop();
                sels.push(Sel { a, h: b });
                self.set_sels(sels);
            }
            return;
        }
        let needle: String = chars[last.lo()..last.hi()].iter().collect();
        let occ = multi::occurrences(&d.text, &needle, false);
        let next = occ.iter().find(|o| o.0 >= last.hi()).or(occ.first()).copied();
        let Some((a, b)) = next else { return };
        if sels.iter().any(|s| s.lo() == a && s.hi() == b) {
            return; // all occurrences are already selected
        }
        if skip {
            sels.pop();
        }
        sels.push(Sel { a, h: b });
        // the new one must be the last (primary) selection
        let mut v = multi::normalize(sels.clone());
        if let Some(pos) = v.iter().position(|s| s.lo() == a && s.hi() == b) {
            let s = v.remove(pos);
            v.push(s);
        }
        let Some(d) = self.docs.get_mut(self.active) else { return };
        d.view.extra = v[..v.len() - 1].to_vec();
        let p = v[v.len() - 1];
        d.view.select = Some((p.a, p.h));
        d.view.extra_hash = hash_text(&d.text);
        d.view.focus = true;
    }
}
