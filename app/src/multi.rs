//! Multiple selections. A selection is (anchor, head) in chars; the head is the moving end.
//! The editor's own cursor (the text box) is the *primary* selection; the rest live in
//! `ViewState::extra`. Edits are applied to all selections at once.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sel {
    pub a: usize,
    pub h: usize,
}

impl Sel {
    pub fn lo(&self) -> usize {
        self.a.min(self.h)
    }
    pub fn hi(&self) -> usize {
        self.a.max(self.h)
    }
    pub fn caret(p: usize) -> Self {
        Sel { a: p, h: p }
    }
    pub fn empty(&self) -> bool {
        self.a == self.h
    }
}

/// Sort and merge overlapping / touching-empty selections.
pub fn normalize(mut v: Vec<Sel>) -> Vec<Sel> {
    v.sort_by_key(|s| (s.lo(), s.hi()));
    let mut out: Vec<Sel> = Vec::new();
    for s in v {
        if let Some(last) = out.last_mut() {
            let overlap = s.lo() < last.hi() || (s.lo() == last.hi() && (s.empty() || last.empty()));
            if overlap {
                let lo = last.lo().min(s.lo());
                let hi = last.hi().max(s.hi());
                *last = if last.a <= last.h { Sel { a: lo, h: hi } } else { Sel { a: hi, h: lo } };
                continue;
            }
        }
        out.push(s);
    }
    out
}

fn byte_of(text: &str, ch: usize) -> usize {
    text.char_indices().nth(ch).map(|(b, _)| b).unwrap_or(text.len())
}

/// Replace `ranges[i]` (char ranges, ascending, non-overlapping) with `repl[i]`.
/// Returns the new text and the new caret (after each replacement), in the same order.
pub fn replace_all(text: &str, ranges: &[(usize, usize)], repl: &[String]) -> (String, Vec<usize>) {
    let mut out = String::with_capacity(text.len() + 16);
    let mut carets = Vec::with_capacity(ranges.len());
    let mut last_b = 0;
    let mut out_chars = 0usize;
    let mut last_ch = 0usize;
    for (i, &(a, b)) in ranges.iter().enumerate() {
        let (ba, bb) = (byte_of(text, a), byte_of(text, b));
        let between = &text[last_b..ba];
        out.push_str(between);
        out_chars += a - last_ch;
        out.push_str(&repl[i]);
        out_chars += repl[i].chars().count();
        carets.push(out_chars);
        last_b = bb;
        last_ch = b;
    }
    out.push_str(&text[last_b..]);
    (out, carets)
}

/// What a key does to every selection.
pub enum Edit {
    Type(String),
    Backspace,
    Delete,
    WordBackspace,
    WordDelete,
    /// Enter: a newline that copies the indent of each selection's line
    Newline,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Character classes of the original's word movement (move "by": "words" / "word_ends").
#[derive(PartialEq, Clone, Copy)]
enum Cls {
    Space,
    Word,
    Punct,
    Newline,
}

fn cls(c: char) -> Cls {
    if c == '\n' {
        Cls::Newline
    } else if is_word(c) {
        Cls::Word
    } else if c.is_whitespace() {
        Cls::Space
    } else {
        Cls::Punct
    }
}

/// Ctrl+Left ("words", stop mask 0x14c1 in 0x14035a1de): the caret stops at the beginning of a
/// word (0x1), the beginning of a run of punctuation (0x400), a line boundary (0x40 / 0x80)
/// and in front of an opening bracket (0x1000).
pub fn stop_left(c: &[char], i: usize) -> usize {
    let mut p = i;
    while p > 0 {
        p -= 1;
        let here = cls(c[p]);
        let before = if p == 0 { Cls::Newline } else { cls(c[p - 1]) };
        let stop = (here == Cls::Word && before != Cls::Word)
            || (here == Cls::Punct && before != Cls::Punct)
            || (here == Cls::Newline && before == Cls::Newline)
            || p == 0
            || (before == Cls::Newline && here != Cls::Space)
            || matches!(c[p], '(' | '{' | '[');
        if stop {
            return p;
        }
    }
    0
}

/// Ctrl+Right ("word_ends", stop mask 0x28c2 in 0x14035a2fc): the caret stops at the end of a
/// word (0x2), the end of a run of punctuation (0x800), the end of a line (0x80), an empty
/// line (0x40) and just after a closing bracket (0x2000).
pub fn stop_right(c: &[char], i: usize) -> usize {
    let mut p = i;
    while p < c.len() {
        p += 1;
        let before = cls(c[p - 1]);
        let here = if p == c.len() { Cls::Newline } else { cls(c[p]) };
        let stop = (before == Cls::Word && here != Cls::Word)
            || (before == Cls::Punct && here != Cls::Punct)
            || here == Cls::Newline
            || matches!(c[p - 1], ')' | '}' | ']');
        if stop {
            return p;
        }
    }
    c.len()
}

fn word_left(c: &[char], mut i: usize) -> usize {
    while i > 0 && !is_word(c[i - 1]) && c[i - 1] != '\n' {
        i -= 1;
    }
    while i > 0 && is_word(c[i - 1]) {
        i -= 1;
    }
    i
}

fn word_right(c: &[char], mut i: usize) -> usize {
    while i < c.len() && !is_word(c[i]) && c[i] != '\n' {
        i += 1;
    }
    while i < c.len() && is_word(c[i]) {
        i += 1;
    }
    i
}

pub fn edit(text: &str, sels: &[Sel], e: &Edit) -> (String, Vec<Sel>) {
    let c: Vec<char> = text.chars().collect();
    let mut ranges = Vec::new();
    let mut repl = Vec::new();
    for s in sels {
        let (lo, hi) = (s.lo(), s.hi());
        let (a, b, r) = match e {
            Edit::Type(t) => (lo, hi, t.clone()),
            Edit::Newline => {
                let ls = line_start(&c, lo);
                let ind: String = c[ls..].iter().take_while(|x| **x == ' ' || **x == '\t').take(lo - ls).collect();
                (lo, hi, format!("\n{ind}"))
            }
            Edit::Backspace => {
                if lo != hi {
                    (lo, hi, String::new())
                } else {
                    (lo.saturating_sub(1), lo, String::new())
                }
            }
            Edit::Delete => {
                if lo != hi {
                    (lo, hi, String::new())
                } else {
                    (lo, (lo + 1).min(c.len()), String::new())
                }
            }
            Edit::WordBackspace => {
                if lo != hi {
                    (lo, hi, String::new())
                } else {
                    (word_left(&c, lo), lo, String::new())
                }
            }
            Edit::WordDelete => {
                if lo != hi {
                    (lo, hi, String::new())
                } else {
                    (lo, word_right(&c, lo), String::new())
                }
            }
        };
        ranges.push((a, b));
        repl.push(r);
    }
    // merge overlapping replacement ranges (e.g. two backspaces at adjacent carets)
    let mut mr: Vec<(usize, usize)> = Vec::new();
    let mut mp: Vec<String> = Vec::new();
    for (r, p) in ranges.into_iter().zip(repl) {
        if let Some(last) = mr.last_mut() {
            if r.0 < last.1 {
                last.1 = last.1.max(r.1);
                mp.last_mut().unwrap().push_str(&p);
                continue;
            }
        }
        mr.push(r);
        mp.push(p);
    }
    let (out, carets) = replace_all(text, &mr, &mp);
    (out, normalize(carets.into_iter().map(Sel::caret).collect()))
}

/// Movement applied to every selection.
#[derive(Clone, Copy, Debug)]
pub enum Move {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    WordLeft,
    WordRight,
    DocStart,
    DocEnd,
}

fn line_start(c: &[char], i: usize) -> usize {
    let mut i = i.min(c.len());
    while i > 0 && c[i - 1] != '\n' {
        i -= 1;
    }
    i
}

fn line_end(c: &[char], i: usize) -> usize {
    let mut i = i.min(c.len());
    while i < c.len() && c[i] != '\n' {
        i += 1;
    }
    i
}

pub fn move_sels(text: &str, sels: &[Sel], mv: Move, extend: bool) -> Vec<Sel> {
    let c: Vec<char> = text.chars().collect();
    let out: Vec<Sel> = sels
        .iter()
        .map(|s| {
            let h = s.h;
            let nh = match mv {
                Move::Left => {
                    if !extend && !s.empty() {
                        s.lo()
                    } else {
                        h.saturating_sub(1)
                    }
                }
                Move::Right => {
                    if !extend && !s.empty() {
                        s.hi()
                    } else {
                        (h + 1).min(c.len())
                    }
                }
                Move::Up => {
                    let ls = line_start(&c, h);
                    if ls == 0 {
                        0
                    } else {
                        let col = h - ls;
                        let ps = line_start(&c, ls - 1);
                        (ps + col).min(ls - 1)
                    }
                }
                Move::Down => {
                    let ls = line_start(&c, h);
                    let le = line_end(&c, h);
                    if le >= c.len() {
                        c.len()
                    } else {
                        let col = h - ls;
                        let ne = line_end(&c, le + 1);
                        (le + 1 + col).min(ne)
                    }
                }
                Move::Home => {
                    // smart home: first non-blank, then column 0
                    let ls = line_start(&c, h);
                    let mut fnb = ls;
                    while fnb < c.len() && (c[fnb] == ' ' || c[fnb] == '\t') {
                        fnb += 1;
                    }
                    if h != fnb && fnb != line_end(&c, h) { fnb } else { ls }
                }
                Move::End => line_end(&c, h),
                Move::WordLeft => stop_left(&c, h),
                Move::WordRight => stop_right(&c, h),
                Move::DocStart => 0,
                Move::DocEnd => c.len(),
            };
            if extend { Sel { a: s.a, h: nh } } else { Sel::caret(nh) }
        })
        .collect();
    normalize(out)
}

/// Split Selection into Lines (split_selection_into_lines, 0x14035fc1e), as read from the original:
/// * when any selection spans more than one line, each selection is cut at every newline (0x1403522e9):
///   one selection per line holding that line's text (an empty line gives an empty one; the part after the
///   last newline too, unless it is empty). Press End or Home afterwards to get plain cursors.
/// * when every selection sits inside one line, each is cut into its words (word begin / end flags of
///   0x140357d04): one selection per word.
/// The new selections replace the old ones; if nothing comes out, one cursor at the start of the first
/// selection is kept.
pub fn split_into_lines(text: &str, sels: &[Sel]) -> Vec<Sel> {
    let c: Vec<char> = text.chars().collect();
    let all_single_line = sels.iter().all(|s| s.hi() <= line_end(&c, s.lo()));
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    let mut out = Vec::new();
    for s in sels {
        if s.empty() {
            out.push(*s);
            continue;
        }
        let (lo, hi) = (s.lo(), s.hi());
        if !all_single_line {
            let mut start = lo;
            for p in lo..hi {
                if c[p] == '\n' {
                    out.push(Sel { a: start, h: p });
                    start = p + 1;
                }
            }
            if hi > start {
                out.push(Sel { a: start, h: hi });
            }
        } else {
            let mut start = lo;
            let mut pending = false;
            for p in lo..=hi {
                let begin = p < c.len() && word(c[p]) && (p == 0 || !word(c[p - 1]));
                let end = p > 0 && word(c[p - 1]) && (p >= c.len() || !word(c[p]));
                if begin {
                    start = p;
                    pending = true;
                } else if end {
                    out.push(Sel { a: start, h: p });
                    pending = false;
                }
            }
            if pending {
                out.push(Sel { a: start, h: hi });
            }
        }
    }
    if out.is_empty() {
        if let Some(first) = sels.first() {
            out.push(Sel::caret(first.lo()));
        }
    }
    normalize(out)
}

/// select_lines (Add Next / Previous Line, 0x14035afaa): EVERY selection gets a new caret one line down
/// (forward) or up, in the same column; a selection that spans text uses its far end (the end when going
/// down, the start when going up), an empty one its caret. The new carets are added to the old selections.
pub fn add_line(text: &str, sels: &[Sel], below: bool) -> Vec<Sel> {
    let c: Vec<char> = text.chars().collect();
    let mut out = sels.to_vec();
    for s in sels {
        let p = if s.empty() {
            s.h
        } else if below {
            s.hi()
        } else {
            s.lo()
        };
        let ls = line_start(&c, p);
        let col = p - ls;
        if below {
            let le = line_end(&c, p);
            if le < c.len() {
                let ne = line_end(&c, le + 1);
                out.push(Sel::caret((le + 1 + col).min(ne)));
            }
        } else if ls > 0 {
            let ps = line_start(&c, ls - 1);
            out.push(Sel::caret((ps + col).min(ls - 1)));
        }
    }
    normalize(out)
}

/// All occurrences of `needle` (char ranges).
pub fn occurrences(text: &str, needle: &str, whole_word: bool) -> Vec<(usize, usize)> {
    if needle.is_empty() {
        return Vec::new();
    }
    let c: Vec<char> = text.chars().collect();
    let n: Vec<char> = needle.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + n.len() <= c.len() {
        if c[i..i + n.len()] == n[..] {
            let ok = !whole_word || ((i == 0 || !is_word(c[i - 1])) && (i + n.len() == c.len() || !is_word(c[i + n.len()])));
            if ok {
                out.push((i, i + n.len()));
                i += n.len();
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Permute the *texts* of the selections among themselves (Edit ▸ Permute Selections).
pub fn permute(text: &str, sels: &[Sel], kind: &str, seed: u64) -> (String, Vec<Sel>) {
    let c: Vec<char> = text.chars().collect();
    let mut parts: Vec<String> = sels.iter().map(|s| c[s.lo()..s.hi()].iter().collect()).collect();
    match kind {
        "sort" => parts.sort_by_key(|p| p.to_lowercase()),
        "sort_case" => parts.sort(),
        "reverse" => parts.reverse(),
        "unique" => {
            let mut seen = std::collections::HashSet::new();
            parts.retain(|p| seen.insert(p.clone()));
        }
        "shuffle" => {
            let mut x = seed | 1;
            for i in (1..parts.len()).rev() {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                parts.swap(i, (x % (i as u64 + 1)) as usize);
            }
        }
        _ => {}
    }
    let kept = parts.len();
    let ranges: Vec<(usize, usize)> = sels.iter().take(kept).map(|s| (s.lo(), s.hi())).collect();
    let mut repl = parts;
    // unique can leave fewer parts than selections: the extra selections are emptied
    let mut ranges_all = ranges;
    for s in sels.iter().skip(kept) {
        ranges_all.push((s.lo(), s.hi()));
        repl.push(String::new());
    }
    let (out, carets) = replace_all(text, &ranges_all, &repl);
    let mut new_sels = Vec::new();
    for (i, &end) in carets.iter().enumerate() {
        let len = repl[i].chars().count();
        new_sels.push(Sel { a: end - len, h: end });
    }
    (out, normalize(new_sels))
}

/// Page Up / Page Down: every caret moves `lines` lines and keeps its column (blank lines in between do not
/// make it forget the column); with `extend` the anchor stays.
pub fn page_sels(text: &str, sels: &[Sel], lines: usize, down: bool, extend: bool) -> Vec<Sel> {
    let chars: Vec<char> = text.chars().collect();
    let mut starts = vec![0usize];
    for (i, c) in chars.iter().enumerate() {
        if *c == '\n' {
            starts.push(i + 1);
        }
    }
    let line_of = |p: usize| starts.partition_point(|&s| s <= p) - 1;
    let line_len = |l: usize| {
        let end = if l + 1 < starts.len() { starts[l + 1] - 1 } else { chars.len() };
        end - starts[l]
    };
    sels.iter()
        .map(|s| {
            let l = line_of(s.h);
            let col = s.h - starts[l];
            let t = if down { (l + lines).min(starts.len() - 1) } else { l.saturating_sub(lines) };
            let h = starts[t] + col.min(line_len(t));
            if extend { Sel { a: s.a, h } } else { Sel::caret(h) }
        })
        .collect()
}

#[cfg(test)]
mod page_tests {
    use super::*;

    #[test]
    fn page_down_keeps_the_column_over_blank_lines() {
        let text = "abcdef

abcdefgh
xy
abcdef";
        // caret at column 5 of line 0, two lines down lands on line 2 column 5
        let r = page_sels(text, &[Sel::caret(5)], 2, true, false);
        assert_eq!(r, vec![Sel::caret(8 + 5)]);
        // three lines down: line 3 is short, the caret goes to its end
        let r = page_sels(text, &[Sel::caret(5)], 3, true, false);
        assert_eq!(r, vec![Sel::caret(17 + 2)]);
        // too far: last line, same column
        let r = page_sels(text, &[Sel::caret(5)], 99, true, false);
        assert_eq!(r, vec![Sel::caret(20 + 5)]);
    }

    #[test]
    fn page_up_and_extend() {
        let text = "ab
cd
ef";
        let r = page_sels(text, &[Sel::caret(7)], 1, false, true);
        assert_eq!(r, vec![Sel { a: 7, h: 4 }]);
        let r = page_sels(text, &[Sel::caret(1)], 5, false, false);
        assert_eq!(r, vec![Sel::caret(1)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn split_and_type() {
        let text = "a\nb\nc";
        // several lines: one selection per line holding its text (as in the original)
        let s = split_into_lines(text, &[Sel { a: 0, h: 5 }]);
        assert_eq!(s, vec![Sel { a: 0, h: 1 }, Sel { a: 2, h: 3 }, Sel { a: 4, h: 5 }]);
        // End puts a caret at the end of every line
        let ends = move_sels(text, &s, Move::End, false);
        let (out, sels) = edit(text, &ends, &Edit::Type("X".into()));
        assert_eq!(out, "aX\nbX\ncX");
        assert_eq!(sels.len(), 3);
        // typing over the selections replaces the text of every line
        let (out2, _) = edit(text, &s, &Edit::Type("Z".into()));
        assert_eq!(out2, "Z\nZ\nZ");
    }
    #[test]
    fn split_one_line_into_words() {
        let text = "foo bar  baz";
        let s = split_into_lines(text, &[Sel { a: 0, h: 12 }]);
        assert_eq!(s, vec![Sel { a: 0, h: 3 }, Sel { a: 4, h: 7 }, Sel { a: 9, h: 12 }]);
    }
    #[test]
    fn add_line_adds_to_every_selection() {
        let text = "one\ntwo\nthree\nfour";
        let s = add_line(text, &[Sel::caret(1), Sel::caret(9)], true);
        assert_eq!(s, vec![Sel::caret(1), Sel::caret(5), Sel::caret(9), Sel::caret(15)]);
    }
    #[test]
    fn backspace_all() {
        let (out, _) = edit("ab\ncd", &[Sel::caret(2), Sel::caret(5)], &Edit::Backspace);
        assert_eq!(out, "a\nc");
    }
    #[test]
    fn move_and_add() {
        let s = move_sels("abc\nabc", &[Sel::caret(1)], Move::Down, false);
        assert_eq!(s[0], Sel::caret(5));
        let s = add_line("abc\nabc", &[Sel::caret(1)], true);
        assert_eq!(s.len(), 2);
        assert_eq!(occurrences("foo bar foo", "foo", true), vec![(0, 3), (8, 11)]);
    }
    #[test]
    fn permute_reverse() {
        let (out, _) = permute("a b c", &[Sel { a: 0, h: 1 }, Sel { a: 2, h: 3 }, Sel { a: 4, h: 5 }], "reverse", 1);
        assert_eq!(out, "c b a");
    }
}

#[cfg(test)]
mod stop_tests {
    use super::*;

    fn ch(s: &str) -> Vec<char> {
        s.chars().collect()
    }

    #[test]
    fn word_stops_follow_the_original_masks() {
        let t = ch("foo(bar) baz");
        // Ctrl+Right: end of foo, after the bracket run, end of bar, after ")", end of baz
        let mut p = 0;
        let mut seen = Vec::new();
        for _ in 0..5 {
            p = stop_right(&t, p);
            seen.push(p);
        }
        assert_eq!(seen, vec![3, 4, 7, 8, 12]);
        // Ctrl+Left: back through word starts and the opening bracket
        let mut p = 12;
        let mut seen = Vec::new();
        for _ in 0..5 {
            p = stop_left(&t, p);
            seen.push(p);
        }
        assert_eq!(seen, vec![9, 7, 4, 3, 0]);
    }
}
