# One-off patch: the person's own Sublime key bindings (Alt+Shift+Up / Down add a cursor).
import io

def rd(p):
    return io.open(p, encoding='utf-8').read()

def wr(p, s):
    io.open(p, 'w', encoding='utf-8', newline='\n').write(s)

def rep(s, old, new):
    assert old in s, old[:80]
    return s.replace(old, new, 1)

p = 'src/app.rs'
s = rd(p)
s = rep(s, 'mod soft;\n', 'mod soft;\nmod userkeys;\n')
s = rep(s, '    soft: HashMap<u64, soft::SoftHist>,\n',
        "    soft: HashMap<u64, soft::SoftHist>,\n    /// the person's own Sublime Text key bindings\n    user_keys: Vec<(KeyboardShortcut, String)>,\n")
s = rep(s, '            soft: HashMap::new(),\n', '            soft: HashMap::new(),\n            user_keys: userkeys::load_user_keymap(),\n')
s = s.replace('        eprintln!("DBG new");\n', '').replace('        eprintln!("DBG fonts");\n', '')
s = s.replace('        if self.frame < 3 { eprintln!("DBG ui {}", self.frame); }\n', '')
wr(p, s)

p = 'src/main.rs'
s = rd(p)
s = s.replace('    eprintln!("DBG main");\n', '')
s = s.replace('Box::new(move |cc| { eprintln!("DBG creator"); Ok(Box::new(app::App::new(cc, screenshot, files))) }),',
              'Box::new(move |cc| Ok(Box::new(app::App::new(cc, screenshot, files)))),')
wr(p, s)

p = 'src/app/keys.rs'
s = rd(p)
s = rep(s, '        // egui ignores extra Shift / Alt when matching, so the most specific shortcut goes first\n',
        '''        // the person's own Sublime key bindings win over the defaults
        let user: Vec<(KeyboardShortcut, String)> = self.user_keys.clone();
        for (k, id) in &user {
            list.retain(|(s, _)| s != k);
            list.push((*k, id.as_str()));
        }
        // egui ignores extra Shift / Alt when matching, so the most specific shortcut goes first
''')
wr(p, s)

p = 'src/app/menus.rs'
s = rd(p)
s = rep(s, 'item(ui, "Add Previous Line", "Ctrl+Alt+Up", "add_line_prev", &mut cmd);',
        '{\n                    let l = self.key_label("add_line_prev", "Ctrl+Alt+Up");\n                    item(ui, "Add Previous Line", &l, "add_line_prev", &mut cmd);\n                }')
s = rep(s, 'item(ui, "Add Next Line", "Ctrl+Alt+Down", "add_line_next", &mut cmd);',
        '{\n                    let l = self.key_label("add_line_next", "Ctrl+Alt+Down");\n                    item(ui, "Add Next Line", &l, "add_line_next", &mut cmd);\n                }')
wr(p, s)

p = 'tools/gen_keytests.py'
s = rd(p)
s = rep(s, "for text in ['Alt+C', 'Alt+Z', 'Alt+M', 'Alt+B', 'Alt+Shift+Up', 'Alt+Shift+Down', 'Ctrl+Alt+Shift+Z']:\n    tests.append((text, '-'))",
        '''for text in ['Alt+C', 'Alt+Z', 'Alt+M', 'Alt+B', 'Ctrl+Alt+Shift+Z']:
    tests.append((text, '-'))

# the person's own Sublime bindings (Packages/User/Default (Windows).sublime-keymap)
import os, json
up = os.path.join(os.environ.get('APPDATA', ''), 'Sublime Text', 'Packages', 'User', 'Default (Windows).sublime-keymap')
if os.path.exists(up):
    try:
        raw = io.open(up, encoding='utf-8').read()
        raw = re.sub(r'(?m)^\\s*//.*$', '', raw)
        raw = re.sub(r',(\\s*[\\]}])', r'\\1', raw)
        for it in json.loads(raw):
            ks = it.get('keys', [])
            if len(ks) == 1 and 'context' not in it and it.get('command') == 'select_lines':
                parts = ks[0].lower().split('+')
                order = [m for m in ('ctrl', 'alt', 'shift') if m in parts]
                names = {'ctrl': 'Ctrl', 'alt': 'Alt', 'shift': 'Shift'}
                text = '+'.join([names[m] for m in order] + [KEYNAMES.get(parts[-1], parts[-1].upper())])
                tests.append((text, 'add_line_prev' if it.get('args', {}).get('forward') is False else 'add_line_next'))
    except Exception as e:
        print('user keymap not read:', e)''')
wr(p, s)
print('patched13')
