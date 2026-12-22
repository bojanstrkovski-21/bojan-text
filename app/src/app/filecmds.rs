//! Right-click menu commands about the file and colors: Insert color with color picker, Open Containing Folder,
//! Open Terminal Here, Copy File Path, Reveal in Side Bar, Show Unsaved Changes, Paste as Markdown.

use super::*;

impl App {
    /// Returns false when `c` is not one of these commands.
    pub(super) fn run_file_cmd(&mut self, c: &str) -> bool {
        match c {
            "insert_color" => self.insert_color(),
            "open_containing" | "open_terminal" | "copy_path" | "reveal_sidebar" => {
                let Some(p) = self.docs.get(self.active).and_then(|d| d.path.clone()) else {
                    self.flash("Save the file first".into());
                    return true;
                };
                let dir = p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
                match c {
                    "open_containing" => {
                        let _ = std::process::Command::new("explorer").arg(format!("/select,{}", p.display())).spawn();
                    }
                    "open_terminal" => {
                        let _ = std::process::Command::new("cmd").args(["/C", "start", "cmd"]).current_dir(&dir).spawn();
                    }
                    "copy_path" => {
                        self.clipboard_set(p.display().to_string());
                        self.flash("File path copied".into());
                    }
                    _ => {
                        self.s.show_sidebar = true;
                        self.flash(format!("In the side bar: {}", p.display()));
                    }
                }
            }
            "show_unsaved" => {
                let Some(d) = self.docs.get(self.active) else { return true };
                let (old, new) = (&d.saved_text, &d.text);
                let ol: Vec<&str> = old.split('\n').collect();
                let nl: Vec<&str> = new.split('\n').collect();
                let mut a = 0;
                while a < ol.len() && a < nl.len() && ol[a] == nl[a] {
                    a += 1;
                }
                let (mut be, mut bn) = (ol.len(), nl.len());
                while be > a && bn > a && ol[be - 1] == nl[bn - 1] {
                    be -= 1;
                    bn -= 1;
                }
                let mut out = format!("--- saved\n+++ unsaved\n@@ from line {} @@\n", a + 1);
                for l in &ol[a..be] {
                    out.push_str(&format!("-{l}\n"));
                }
                for l in &nl[a..bn] {
                    out.push_str(&format!("+{l}\n"));
                }
                if a == be && a == bn {
                    out.push_str("No changes since the last save.\n");
                }
                let title = format!("{} (unsaved changes)", d.title);
                self.open_generated(&title, out, false);
            }
            "paste_md" => self.run("paste"),
            _ => return false,
        }
        true
    }

    fn insert_color(&mut self) {
        let Some(d) = self.docs.get(self.active) else { return };
        let (a, b) = d.view.cursor.map(|(a, b)| (a.min(b), a.max(b))).unwrap_or((0, 0));
        let (lo, hi) = (char_to_byte(&d.text, a), char_to_byte(&d.text, b));
        let id = d.id;
        if let Some(m) = crate::colors::find_colors(&d.text, false).into_iter().find(|m| m.start <= lo && hi <= m.end) {
            self.begin_color_edit(id, m);
            return;
        }
        let ins = "#ffffff";
        let d = &mut self.docs[self.active];
        d.text.replace_range(lo..hi, ins);
        let m = crate::colors::ColorMatch { start: lo, end: lo + ins.len(), color: crate::colors::Rgba::from_u8(255, 255, 255, 255), kind: crate::colors::ColorKind::Hex };
        self.begin_color_edit(id, m);
    }
}
