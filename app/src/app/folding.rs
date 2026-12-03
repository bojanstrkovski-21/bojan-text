//! Code folding commands (Edit > Code Folding): Fold, Unfold, Unfold All, Fold All, Fold Level 2-9.
//! A foldable region starts at a line that is followed by more deeply indented lines and ends at the last of them.
//! Folded lines stay in the text; the text view draws them with no height and shows a "…" marker after the first line.

use super::*;
use crate::textops::{fold_depths, fold_regions};

impl App {
    fn cursor_line(&self) -> usize {
        let Some(d) = self.docs.get(self.active) else { return 0 };
        let c = d.view.cursor.map(|c| c.0).unwrap_or(0);
        d.text[..char_to_byte(&d.text, c)].matches('\n').count()
    }

    /// Put the cursor at the end of line `line` (so it is never inside folded lines).
    fn cursor_to_line_end(&mut self, line: usize) {
        let Some(d) = self.docs.get(self.active) else { return };
        let mut start = 0usize;
        for (n, l) in d.text.split('\n').enumerate() {
            if n == line {
                let c = byte_to_char(&d.text, start + l.len());
                self.select(c, c);
                return;
            }
            start += l.len() + 1;
        }
    }

    pub(super) fn has_folds(&self) -> bool {
        self.docs.get(self.active).map(|d| !d.view.folds.is_empty()).unwrap_or(false)
    }

    /// The cursor is inside a tag that has attributes (Edit ▸ Code Folding ▸ Fold Tag Attributes).
    pub(super) fn tag_attrs_here(&self) -> bool {
        let Some(d) = self.docs.get(self.active) else { return false };
        let c = d.view.cursor.map(|c| c.0).unwrap_or(0);
        crate::textops::tag_attr_span(&d.text, c).is_some()
    }

    pub(super) fn has_foldable(&self) -> bool {
        self.docs.get(self.active).map(|d| d.text.len() < 2_000_000 && !fold_regions(&d.text, self.s.tab_size.max(1)).is_empty()).unwrap_or(false)
    }

    /// Returns false when the id is not a folding command.
    pub(super) fn run_fold(&mut self, id: &str) -> bool {
        let tab = self.s.tab_size.max(1);
        match id {
            "fold" => {
                let cl = self.cursor_line();
                let Some(d) = self.docs.get_mut(self.active) else { return true };
                let regs = fold_regions(&d.text, tab);
                // the innermost region around the cursor line that is not folded yet
                let pick = regs.iter().filter(|r| r.0 <= cl && cl <= r.1 && !d.view.folds.iter().any(|f| f.0 == r.0)).max_by_key(|r| r.0).copied();
                match pick {
                    Some((h, l, _)) => {
                        d.view.folds.push((h, l));
                        self.cursor_to_line_end(h);
                    }
                    None => self.log("Nothing to fold here"),
                }
            }
            "unfold" => {
                let cl = self.cursor_line();
                if let Some(d) = self.docs.get_mut(self.active) {
                    d.view.folds.retain(|&(h, l)| !(h <= cl && cl <= l));
                }
            }
            "unfold_all" => {
                if let Some(d) = self.docs.get_mut(self.active) {
                    d.view.folds.clear();
                }
            }
            "fold_tag" => {
                let Some(d) = self.docs.get(self.active) else { return true };
                let c = d.view.cursor.map(|c| c.0).unwrap_or(0);
                let Some((a, b)) = crate::textops::tag_attr_span(&d.text, c) else {
                    self.flash("No tag attributes here".into());
                    return true;
                };
                let h = hash_text(&d.text);
                let ch = byte_to_char(&d.text, a);
                if let Some(d) = self.docs.get_mut(self.active) {
                    if d.view.attr_hash != h {
                        d.view.attr_folds.clear();
                        d.view.attr_hash = h;
                    }
                    if !d.view.attr_folds.iter().any(|&(x, y)| x == a && y == b) {
                        d.view.attr_folds.push((a, b));
                    }
                    d.view.select = Some((ch, ch));
                }
            }
            _ if id.starts_with("fold_level:") => {
                let n: usize = id["fold_level:".len()..].parse().unwrap_or(1);
                let cl = self.cursor_line();
                let Some(d) = self.docs.get_mut(self.active) else { return true };
                let depths = fold_depths(&fold_regions(&d.text, tab));
                let mut moved = None;
                for &(h, l, depth) in &depths {
                    if depth == n && !d.view.folds.iter().any(|f| f.0 == h) {
                        d.view.folds.push((h, l));
                        if cl > h && cl <= l {
                            moved = Some(h);
                        }
                    }
                }
                if let Some(h) = moved {
                    self.cursor_to_line_end(h);
                }
            }
            _ => return false,
        }
        true
    }
}
