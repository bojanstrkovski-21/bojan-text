//! Soft Undo / Soft Redo (Edit ▸ Undo Selection, Ctrl+U / Ctrl+Shift+U).
//!
//! The original's soft undo goes back one small step at a time: every single edit and every
//! change of the selection is its own step (the normal Undo, Ctrl+Z, groups typing together).
//! Each file keeps a list of (text, selection) snapshots, one per change seen between frames.

use super::*;

const MAX_STEPS: usize = 1000;
/// files bigger than this are not tracked (soft undo then falls back to a normal undo)
const MAX_BYTES: usize = 1_000_000;

#[derive(Default)]
pub struct SoftHist {
    steps: Vec<(String, (usize, usize))>,
    pos: usize,
    /// frames after a step during which the text box is still moving its cursor to the restored one
    settle: u8,
}

impl SoftHist {
    /// Remember `text` / `cur` when it differs from the last snapshot.
    pub fn record(&mut self, text: &str, cur: (usize, usize)) {
        if self.steps.is_empty() {
            self.steps.push((text.to_string(), cur));
            self.pos = 0;
            return;
        }
        let (t, c) = &self.steps[self.pos];
        if t == text && self.settle > 0 {
            self.settle -= 1;
            self.steps[self.pos].1 = cur;
            return;
        }
        if t == text && *c == cur {
            return;
        }
        self.settle = 0;
        self.steps.truncate(self.pos + 1);
        self.steps.push((text.to_string(), cur));
        if self.steps.len() > MAX_STEPS {
            self.steps.remove(0);
        }
        self.pos = self.steps.len() - 1;
    }

    /// Move one step back or forward; returns the state to show, or None at either end.
    pub fn step(&mut self, back: bool) -> Option<(String, (usize, usize))> {
        let target = if back { self.pos.checked_sub(1) } else if self.pos + 1 < self.steps.len() { Some(self.pos + 1) } else { None }?;
        self.pos = target;
        self.settle = 4;
        Some(self.steps[target].clone())
    }
}

impl App {
    /// Record the active file's state when it differs from the last snapshot.
    pub(super) fn soft_track(&mut self) {
        let Some(d) = self.docs.get(self.active) else { return };
        if d.text.len() > MAX_BYTES {
            return;
        }
        let cur = d.view.cursor.unwrap_or((0, 0));
        let text = d.text.clone();
        self.soft.entry(d.id).or_default().record(&text, cur);
    }

    /// One step back (`back`) or forward through the active file's history.
    pub(super) fn soft_step(&mut self, back: bool) {
        self.soft_track();
        let Some(d) = self.docs.get_mut(self.active) else { return };
        let Some(h) = self.soft.get_mut(&d.id) else {
            self.run(if back { "undo" } else { "redo" });
            return;
        };
        if d.text.len() > MAX_BYTES {
            self.run(if back { "undo" } else { "redo" });
            return;
        }
        let Some((text, (head, anchor))) = h.step(back) else { return };
        d.text = text;
        d.view.select = Some((anchor, head));
        d.view.extra.clear();
        d.view.focus = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_edit_and_selection_is_its_own_step() {
        let mut h = SoftHist::default();
        h.record("", (0, 0));
        h.record("a", (1, 1));
        h.record("ab", (2, 2));
        h.record("ab", (0, 2)); // only the selection changed
        assert_eq!(h.step(true), Some(("ab".to_string(), (2, 2))));
        assert_eq!(h.step(true), Some(("a".to_string(), (1, 1))));
        assert_eq!(h.step(true), Some((String::new(), (0, 0))));
        assert_eq!(h.step(true), None);
        assert_eq!(h.step(false), Some(("a".to_string(), (1, 1))));
    }

    #[test]
    fn a_new_edit_drops_the_redo_steps() {
        let mut h = SoftHist::default();
        h.record("", (0, 0));
        h.record("a", (1, 1));
        h.step(true);
        for _ in 0..5 {
            h.record("", (0, 0)); // the window settling on the restored state
        }
        h.record("x", (1, 1));
        assert_eq!(h.step(false), None);
        assert_eq!(h.step(true), Some((String::new(), (0, 0))));
    }
}
