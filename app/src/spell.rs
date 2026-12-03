//! Spell checking with Hunspell-style dictionaries (the original's
//! `Packages/Language - English/en_US.dic` + `.aff`, read from the Sublime package).
//!
//! Rules from the original: `spell_check` default false, `dictionary` default
//! `Packages/Language - English/en_US.dic` (function 0x14034676c), and the default
//! `spelling_selector` decides which text is checked (see `is_checked`).

use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};

pub struct Dict {
    pub name: String,
    exact: HashSet<String>,
}

struct Rule {
    suffix: bool,
    strip: String,
    add: String,
    cond: fancy_regex::Regex,
    cross: bool,
}

fn latin1(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| b as char).collect()
}

/// (display name, file stem) of the dictionaries found in `Language - *.sublime-package` files.
pub fn find_dictionaries(dirs: &[PathBuf]) -> Vec<(String, PathBuf, String)> {
    let mut out = Vec::new();
    for d in dirs {
        let Ok(rd) = std::fs::read_dir(d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
            if !(name.starts_with("Language - ") && name.ends_with(".sublime-package")) {
                continue;
            }
            let Ok(f) = std::fs::File::open(&p) else { continue };
            let Ok(mut z) = zip::ZipArchive::new(f) else { continue };
            for i in 0..z.len() {
                if let Ok(en) = z.by_index(i) {
                    if let Ok(n) = en.name().map(|s| s.to_string()) {
                        if let Some(stem) = n.strip_suffix(".dic") {
                            let label = match stem {
                                "en_US" => "English (American)".to_string(),
                                "en_GB" => "English (British)".to_string(),
                                other => other.to_string(),
                            };
                            out.push((label, p.clone(), stem.to_string()));
                        }
                    }
                }
            }
        }
    }
    out
}

fn read_entry(pkg: &Path, name: &str) -> Option<Vec<u8>> {
    let f = std::fs::File::open(pkg).ok()?;
    let mut z = zip::ZipArchive::new(f).ok()?;
    let mut e = z.by_name(name).ok()?;
    let mut v = Vec::new();
    e.read_to_end(&mut v).ok()?;
    Some(v)
}

pub fn load(pkg: &Path, stem: &str, label: &str) -> Option<Dict> {
    let dic = latin1(&read_entry(pkg, &format!("{stem}.dic"))?);
    let aff = latin1(&read_entry(pkg, &format!("{stem}.aff"))?);
    // affix rules
    let mut rules: HashMap<char, Vec<Rule>> = HashMap::new();
    let mut cross: HashMap<(bool, char), bool> = HashMap::new();
    for line in aff.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 4 && (parts[0] == "SFX" || parts[0] == "PFX") {
            let suffix = parts[0] == "SFX";
            let flag = parts[1].chars().next().unwrap_or(' ');
            if parts.len() == 4 && (parts[2] == "Y" || parts[2] == "N") {
                cross.insert((suffix, flag), parts[2] == "Y");
                continue;
            }
            if parts.len() >= 5 {
                let strip = if parts[2] == "0" { String::new() } else { parts[2].to_string() };
                let add = if parts[3] == "0" { String::new() } else { parts[3].split('/').next().unwrap_or("").to_string() };
                let cond_text = parts[4];
                let pat = if cond_text == "." { ".*".to_string() } else if suffix { format!("{cond_text}$") } else { format!("^{cond_text}") };
                if let Ok(cond) = fancy_regex::Regex::new(&pat) {
                    let cr = *cross.get(&(suffix, flag)).unwrap_or(&false);
                    rules.entry(flag).or_default().push(Rule { suffix, strip, add, cond, cross: cr });
                }
            }
        }
    }
    let apply = |w: &str, r: &Rule| -> Option<String> {
        if !r.cond.is_match(w).unwrap_or(false) {
            return None;
        }
        if r.suffix {
            let base = if r.strip.is_empty() { w } else { w.strip_suffix(r.strip.as_str())? };
            Some(format!("{base}{}", r.add))
        } else {
            let base = if r.strip.is_empty() { w } else { w.strip_prefix(r.strip.as_str())? };
            Some(format!("{}{base}", r.add))
        }
    };
    let mut exact: HashSet<String> = HashSet::with_capacity(200_000);
    for (i, line) in dic.lines().enumerate() {
        if i == 0 && line.trim().chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (word, flags) = match line.split_once('/') {
            Some((w, f)) => (w, f.split_whitespace().next().unwrap_or("")),
            None => (line.split_whitespace().next().unwrap_or(""), ""),
        };
        if word.is_empty() {
            continue;
        }
        exact.insert(word.to_string());
        let mut sfx_forms: Vec<(String, bool)> = Vec::new();
        let mut pfx_rules: Vec<&Rule> = Vec::new();
        for f in flags.chars() {
            if let Some(rs) = rules.get(&f) {
                for r in rs {
                    if let Some(form) = apply(word, r) {
                        if r.suffix {
                            sfx_forms.push((form.clone(), r.cross));
                        } else {
                            pfx_rules.push(r);
                        }
                        exact.insert(form);
                    }
                }
            }
        }
        // prefix + suffix together when both allow it
        for pr in &pfx_rules {
            if !pr.cross {
                continue;
            }
            for (sf, c) in &sfx_forms {
                if *c {
                    if let Some(both) = apply(sf, pr) {
                        exact.insert(both);
                    }
                }
            }
        }
    }
    Some(Dict { name: label.to_string(), exact })
}

impl Dict {
    pub fn len(&self) -> usize {
        self.exact.len()
    }

    /// Hunspell-style case handling: lower-case text matches a lower-case entry,
    /// Capitalized or ALL CAPS text also matches the lower-case entry.
    pub fn ok(&self, w: &str) -> bool {
        if self.exact.contains(w) {
            return true;
        }
        let lower = w.to_lowercase();
        let all_caps = w.chars().filter(|c| c.is_alphabetic()).all(|c| c.is_uppercase());
        let cap = w.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) && w.chars().skip(1).all(|c| !c.is_uppercase());
        if (all_caps || cap) && self.exact.contains(&lower) {
            return true;
        }
        if all_caps {
            // "McDonald" style entries stored capitalised
            let mut c = lower.chars();
            if let Some(f) = c.next() {
                let capped: String = f.to_uppercase().chain(c).collect();
                if self.exact.contains(&capped) {
                    return true;
                }
            }
        }
        false
    }
}

/// Words in `text` (byte ranges): letters with inner apostrophes; numbers are ignored.
pub fn words(text: &str, base: usize, out: &mut Vec<(usize, usize)>) {
    let mut start: Option<usize> = None;
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut i = 0;
    while i < chars.len() {
        let (b, c) = chars[i];
        let is_letter = c.is_alphabetic() || c == '\u{2019}' && start.is_some();
        let is_apos = (c == '\'' || c == '\u{2019}') && start.is_some() && chars.get(i + 1).map(|n| n.1.is_alphabetic()).unwrap_or(false);
        if is_letter || is_apos {
            if start.is_none() {
                start = Some(b);
            }
        } else if let Some(s) = start.take() {
            out.push((base + s, base + b));
        }
        i += 1;
    }
    if let Some(s) = start {
        out.push((base + s, base + text.len()));
    }
}

/// The default `spelling_selector` (Preferences.sublime-settings):
/// `markup.raw, source string.quoted - punctuation - meta.preprocessor.include,
///  source comment - source comment.block.preprocessor,
///  -(source, constant, keyword, storage, support, variable, markup.underline.link, meta.tag)`
pub fn is_checked(scopes: &[String]) -> bool {
    let has = |p: &str| scopes.iter().any(|s| s.starts_with(p));
    if has("markup.raw") {
        return true;
    }
    if has("source") {
        if has("punctuation") {
            return false;
        }
        if has("string.quoted") && !has("meta.preprocessor.include") {
            return true;
        }
        if has("comment") && !has("comment.block.preprocessor") {
            return true;
        }
        return false;
    }
    // text outside code
    !["constant", "keyword", "storage", "support", "variable", "markup.underline.link", "meta.tag"].iter().any(|p| has(p))
}
