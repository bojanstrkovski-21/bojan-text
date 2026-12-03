# View > Syntax like the original's (reference/05-view-06.png): "Open all with current extension as...",
# then the syntaxes in alphabetical order; a package with several visible syntaxes becomes a sub-menu named
# after the package (ASP, Clojure, Go, Markdown, SQL ...), single ones stay at the top; Plain Text is checked.
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/app/menus.rs'
s = rd(p)
s = rep(s, '''                ui.menu_button("Syntax", |ui| {
 menu_look(ui);
                    egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                        for s in &syntaxes {
                            check(ui, s, "", *s == cur_syntax, &format!("syntax:{s}"), &mut cmd);
                        }
                    });
                });''', '''                ui.menu_button("Syntax", |ui| {
                    menu_look(ui);
                    egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height() - 40.0).show(ui, |ui| {
                        ui.menu_button("Open all with current extension as…", |ui| {
                            menu_look(ui);
                            egui::ScrollArea::vertical().max_height(ui.ctx().content_rect().height() - 40.0).show(ui, |ui| {
                                for s in &syntaxes {
                                    item(ui, s, "", &format!("assign_syntax:{s}"), &mut cmd);
                                }
                            });
                        });
                        ui.separator();
                        for entry in &syntax_entries {
                            match entry {
                                SyntaxEntry::One(s) => check(ui, s, "", *s == cur_syntax, &format!("syntax:{s}"), &mut cmd),
                                SyntaxEntry::Group(label, names) => {
                                    ui.menu_button(label.as_str(), |ui| {
                                        menu_look(ui);
                                        for s in names {
                                            check(ui, s, "", *s == cur_syntax, &format!("syntax:{s}"), &mut cmd);
                                        }
                                    });
                                }
                            }
                        }
                    });
                });''')
s = rep(s, 'const MULTI: &str', '''/// One row of View > Syntax: a syntax, or a package with several syntaxes as a sub-menu.
enum SyntaxEntry {
    One(String),
    Group(String, Vec<String>),
}

/// Packages that have two visible syntaxes but are listed flat in the original (reference/05-view-06.png:
/// "C" and "C++" and "DTD" are top-level entries).
const FLAT_PACKAGES: [&str; 2] = ["C++", "XML"];

fn syntax_entries(syntaxes: &[String], report: Option<&highlight::PackageReport>) -> Vec<SyntaxEntry> {
    let mut grouped: Vec<(String, Vec<String>)> = Vec::new();
    let mut taken: HashSet<String> = HashSet::new();
    if let Some(r) = report {
        for pkg in &r.packages {
            if FLAT_PACKAGES.contains(&pkg.name.as_str()) {
                continue;
            }
            let mut names: Vec<String> = pkg.syntaxes_loaded.iter().filter(|n| syntaxes.contains(n)).cloned().collect();
            names.sort_by_key(|s| s.to_lowercase());
            names.dedup();
            if names.len() >= 2 {
                for n in &names {
                    taken.insert(n.clone());
                }
                grouped.push((pkg.name.clone(), names));
            }
        }
    }
    let mut out: Vec<SyntaxEntry> = syntaxes.iter().filter(|s| !taken.contains(*s)).map(|s| SyntaxEntry::One(s.clone())).collect();
    out.extend(grouped.into_iter().map(|(l, n)| SyntaxEntry::Group(l, n)));
    let key = |e: &SyntaxEntry| match e {
        SyntaxEntry::One(s) | SyntaxEntry::Group(s, _) => s.to_lowercase(),
    };
    out.sort_by_key(|e| key(e));
    out
}

const MULTI: &str''')
s = rep(s, '        let builds = self.build_systems();\n', '        let syntax_entries = syntax_entries(&syntaxes, self.pkg_report.as_ref());\n        let builds = self.build_systems();\n')
s = rep(s, '            _ if c.starts_with("syntax:") => {', '''            _ if c.starts_with("assign_syntax:") => {
                // every open file with the same extension as the current one
                let name = c["assign_syntax:".len()..].to_string();
                let ext = self.docs.get(self.active).and_then(|d| d.path.as_ref().and_then(|p| p.extension().map(|e| e.to_string_lossy().to_string())));
                if let Some(ext) = ext {
                    for d in self.docs.iter_mut() {
                        if d.path.as_ref().and_then(|p| p.extension().map(|e| e.to_string_lossy() == ext)).unwrap_or(false) {
                            d.syntax_override = Some(name.clone());
                            d.view.hl.invalidate();
                        }
                    }
                } else if let Some(d) = self.docs.get_mut(self.active) {
                    d.syntax_override = Some(name);
                    d.view.hl.invalidate();
                }
            }
            _ if c.starts_with("syntax:") => {''')
wr(p, s)
print('patched18')
