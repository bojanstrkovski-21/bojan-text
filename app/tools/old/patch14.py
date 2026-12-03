# One-off patch: apply the person's Sublime Preferences.sublime-settings (step 2 of PLAN.md).
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/app/userkeys.rs'
s = rd(p)
s = rep(s, 'fn clean_json(text: &str) -> String {', 'pub(super) fn clean_json(text: &str) -> String {')
wr(p, s)

p = 'src/app/userprefs.rs'
s = rd(p)
s = rep(s, '        self.select_user_scheme();\n    }', '        let found = self.select_user_scheme();\n        self.user_scheme_pending = self.user_scheme.is_some() && !found;\n    }')
s = rep(s, 'pub(super) fn select_user_scheme(&mut self) {\n        let Some(stem) = self.user_scheme.clone() else { return };',
        'pub(super) fn select_user_scheme(&mut self) -> bool {\n        let Some(stem) = self.user_scheme.clone() else { return false };')
s = rep(s, '            self.scheme_idx = i;\n            self.s.scheme = stem;\n        }\n    }',
        '            self.scheme_idx = i;\n            self.s.scheme = stem;\n            return true;\n        }\n        false\n    }')
wr(p, s)

p = 'src/app.rs'
s = rd(p)
s = rep(s, 'mod userkeys;\n', 'mod userkeys;\nmod userprefs;\n')
s = rep(s, '    user_keys_check: Instant,\n',
        '    user_keys_check: Instant,\n    /// the person\'s own Sublime preferences (font, size, colour scheme, tab style ...)\n    user_prefs_mtime: Option<std::time::SystemTime>,\n    user_prefs_check: Instant,\n    user_scheme: Option<String>,\n    user_scheme_pending: bool,\n')
s = rep(s, '            user_keys_check: Instant::now(),\n',
        '            user_keys_check: Instant::now(),\n            user_prefs_mtime: userprefs::prefs_path().and_then(|p| std::fs::metadata(p).ok()).and_then(|m| m.modified().ok()),\n            user_prefs_check: Instant::now(),\n            user_scheme: None,\n            user_scheme_pending: false,\n')
s = rep(s, '        let session = if std::env::args().any(|a| a == "--new-window") { None } else { session };\n',
        '        // the person\'s own Sublime preferences win over the stored ones\n        app.apply_user_prefs();\n        if app.fonts_dirty {\n            app.fonts_dirty = false;\n            theme::install_fonts_with(&cc.egui_ctx, app.s.font_file.as_deref());\n        }\n        let session = if std::env::args().any(|a| a == "--new-window") { None } else { session };\n')
s = rep(s, '                    self.scheme_idx = self.schemes.iter().position(|s| s.name == current).unwrap_or(0);\n                    let total',
        '                    self.scheme_idx = self.schemes.iter().position(|s| s.name == current).unwrap_or(0);\n                    if self.user_scheme_pending {\n                        let found = self.select_user_scheme();\n                        self.user_scheme_pending = !found;\n                    }\n                    let total')
wr(p, s)

p = 'src/app/keys.rs'
s = rd(p)
s = rep(s, '        self.reload_user_keys();', '        self.reload_user_keys();\n        self.reload_user_prefs();')
wr(p, s)
print('patched14')
