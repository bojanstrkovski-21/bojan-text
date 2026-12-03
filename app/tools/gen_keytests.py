# Generates src/app/keytests.rs from the ORIGINAL's key map (tools/original_keymap.txt, copied
# from Default (Windows).sublime-keymap): every binding of the original, pressed as written there,
# must run the matching Bojan Text command. Also writes tools/keymap_report.txt.
import io, re, json

TABLE = io.open('tools/original_keymap.txt', encoding='utf-8').read().splitlines()

KEYNAMES = {
    'up': 'Up', 'down': 'Down', 'left': 'Left', 'right': 'Right', 'pageup': 'Pageup', 'pagedown': 'Pagedown',
    'space': 'Space', 'tab': 'Tab', 'enter': 'Enter', 'escape': 'Escape', 'backspace': 'Backspace',
    'delete': 'Delete', 'break': 'Break', 'insert': 'Insert', 'equals': '=', 'home': 'Home', 'end': 'End',
}

def shortcut_text(keys):
    steps = []
    for step in keys.split(' , '):
        parts = step.strip().split('+')
        if step.strip().endswith('++'):
            return None  # "ctrl++": the plus key itself, not testable as text
        mods, key = parts[:-1], parts[-1]
        if key == '' and parts[-2:] == ['', '']:
            return None
        if key.startswith('keypad') or key == 'context_menu':
            return None
        if 'shift' in mods and key == 'equals':
            return None  # Windows reports Ctrl+Shift+= as Ctrl++ (zoom in)
        out = []
        for m in mods:
            out.append({'ctrl': 'Ctrl', 'shift': 'Shift', 'alt': 'Alt'}[m])
        k = KEYNAMES.get(key, key.upper() if len(key) == 1 or re.fullmatch(r'f\d+', key) else key)
        out.append(k)
        steps.append('+'.join(out))
    return ', '.join(steps)

# command -> id, or a function of the argument text
NATIVE = {'left_delete', 'right_delete', 'insert', 'undo', 'redo', 'redo_or_repeat', 'cut', 'copy', 'paste',
          'move', 'move_to', 'select_all', 'cancel', 'select', 'select_lines_unused', 'context_menu',
          'primary_j_changed', 'hide_panel', 'hide_overlay', 'hide_popup', 'hide_auto_complete', 'clear_fields',
          'next_field', 'prev_field', 'commit_completion', 'auto_complete_open_link', 'next_view_in_stack_unused',
          'close_transient', 'insert_snippet', 'wrap_block', 'auto_indent_tag', 'toggle_case_sensitive',
          'toggle_regex', 'toggle_whole_word', 'toggle_preserve_case', 'find_all', 'replace_all', 'chain',
          'auto_complete', 'goto_definition_side', 'expand_snippet', 'indent_ctx'}
SIMPLE = {
    'new_window': 'new_window', 'close_window': 'close_window', 'prompt_open_file': 'open',
    'reopen_last_file': 'reopen_closed', 'new_file': 'new', 'save': 'save', 'prompt_save_as': 'save_as',
    'close_file': 'close', 'close': 'close', 'toggle_side_bar': 'toggle_sidebar',
    'toggle_full_screen': 'fullscreen', 'toggle_distraction_free': 'distraction_free',
    'paste_and_indent': 'paste_indent', 'paste_from_history': 'paste_history',
    'next_view': 'next_tab', 'prev_view': 'prev_tab', 'next_view_in_stack': 'next_in_stack',
    'prev_view_in_stack': 'prev_in_stack', 'split_selection_into_lines': 'split_lines',
    'indent': 'indent', 'unindent': 'unindent', 'find_under_expand': 'quick_add_next',
    'find_under_expand_skip': 'quick_skip_next', 'close_tag': 'close_tag', 'toggle_record_macro': 'record_macro',
    'run_macro': 'play_macro', 'prompt_select_workspace': 'switch_project', 'goto_reference': 'goto_reference',
    'goto_symbol_in_project': 'goto_symbol_project', 'jump_back': 'jump_back', 'jump_forward': 'jump_forward',
    'replace_next': 'replace_next', 'find_next': 'find_next', 'find_prev': 'find_prev', 'find_under': 'quick_find',
    'find_under_prev': 'quick_find_prev', 'find_all_under': 'find_all_under', 'slurp_find_string': 'use_sel_find',
    'slurp_replace_string': 'use_sel_replace', 'next_result': 'next_result', 'prev_result': 'prev_result',
    'next_modification': 'next_mod', 'prev_modification': 'prev_mod', 'revert_hunk': 'revert_mod',
    'revert_modification': 'revert_mod', 'next_misspelling': 'next_misspelling', 'prev_misspelling': 'prev_misspelling',
    'swap_line_up': 'swap_up', 'swap_line_down': 'swap_down', 'join_lines': 'join_lines', 'duplicate_line': 'dup_line',
    'show_scope_name': 'scope_name', 'cancel_build': 'cancel_build', 'transpose': 'transpose',
    'focus_side_bar': 'focus_side_bar', 'close_pane': 'close_group', 'select_last_tab': 'tab_last',
    'focus_to_left': 'focus_left', 'focus_to_right': 'focus_right', 'next_bookmark': 'next_bookmark',
    'prev_bookmark': 'prev_bookmark', 'clear_bookmarks_all': 'clear_bookmarks', 'select_all_bookmarks': 'select_all_bookmarks',
    'wrap_lines': 'wrap_at:0', 'upper_case': 'upper', 'lower_case': 'lower', 'set_mark': 'set_mark',
    'select_to_mark': 'select_to_mark', 'delete_to_mark': 'delete_to_mark', 'swap_with_mark': 'swap_with_mark',
    'yank': 'yank', 'show_at_center': 'scroll_to_sel', 'increase_font_size': 'zoom_in', 'decrease_font_size': 'zoom_out',
    'soft_undo': 'soft_undo', 'soft_redo': 'soft_redo', 'scroll_lines_up': 'scroll_up',
}
UNSUPPORTED = {
    'toggle_overwrite': 'na:Overwrite mode', 'fold': 'fold', 'unfold': 'unfold',
    'unfold_all': 'unfold_all', 'fold_tag_attributes': 'na:Code folding',
    'toggle_inline_diff': 'na:The inline diff', 'unselect_others': 'na:Tab multi-selection',
    'unselect_to_left': 'na:Tab multi-selection', 'unselect_to_right': 'na:Tab multi-selection',
    'select_to_left': 'na:Tab multi-selection', 'select_to_right': 'na:Tab multi-selection',
    'goto_definition': None,
}

def map_row(keys, cmd, args, ctx):
    a = args
    if 'side_by_side' in a:
        return None
    if cmd in ('select_lines',):
        return 'add_line_prev' if '"forward": false' in a else 'add_line_next'
    if cmd == 'expand_selection':
        for k, v in (('"line_prev"', 'expand_line_up'), ('"line"', 'expand_line'), ('"scope"', 'expand_scope'),
                     ('"smart"', 'expand_tag'), ('"brackets"', 'expand_brackets'), ('"tag"', None)):
            if k in a:
                return v
    if cmd == 'move_to' and '"brackets"' in a:
        return 'matching_bracket'
    if cmd == 'scroll_lines':
        return 'scroll_up' if '1.0' in a and '-1.0' not in a else 'scroll_down'
    if cmd == 'reindent':
        return 'reindent' if not ctx else None
    if cmd == 'switch_file':
        return 'switch_header'
    if cmd == 'show_overlay':
        if '"command_palette"' in a:
            return 'palette_cmd'
        if '"show_files"' in a:
            return 'goto_anything'
        if '"@"' in a:
            return 'goto_symbol'
        if '":"' in a:
            return 'goto_line'
        if '"#"' in a:
            return 'goto_words'
    if cmd == 'goto_definition':
        return None if 'side_by_side' in a else 'goto_def'
    if cmd == 'show_panel':
        if 'incremental_find' in a or '"find"' in a and 'find_in_files' not in a:
            return 'find'
        if '"replace"' in a:
            return 'replace'
        if 'find_in_files' in a:
            return 'find_in_files'
        if '"console"' in a:
            return 'console'
        if 'output.exec' in a:
            return 'show_build'
    if cmd == 'toggle_setting' and 'spell_check' in a:
        return 'toggle_spell'
    if cmd == 'delete_word':
        return 'del_word_fwd' if '"forward": true' in a else 'del_word_back'
    if cmd == 'toggle_comment':
        return 'block_comment' if '"block": true' in a else 'comment'
    if cmd == 'build':
        return 'build_with' if 'select' in a else 'build'
    if cmd == 'sort_lines':
        return 'sort_case' if '"case_sensitive": true' in a else 'sort_lines'
    if cmd == 'set_layout':
        m = {'alt+shift+1': 'layout:1:1', 'alt+shift+2': 'layout:2:2', 'alt+shift+3': 'layout:3:3',
             'alt+shift+4': 'layout:4:4', 'alt+shift+5': 'layout:4:2', 'alt+shift+8': 'layout:2:1',
             'alt+shift+9': 'layout:3:1'}
        return m.get(keys)
    if cmd in ('focus_group', 'move_to_group'):
        n = int(re.search(r'"group": (\d)', a).group(1)) + 1
        return ('focus_group:%d' if cmd == 'focus_group' else 'move_group:%d') % n
    if cmd == 'select_by_index':
        return 'tab:%d' % (int(re.search(r'"index": (\d)', a).group(1)) + 1)
    if cmd == 'new_pane':
        return 'new_group' if '"move": false' in a else 'move_new_group'
    if cmd == 'focus_neighboring_group':
        return 'focus_group_prev' if '"forward": false' in a else 'focus_group_next'
    if cmd == 'move_to_neighboring_group':
        return 'move_group_prev' if '"forward": false' in a else 'move_group_next'
    if cmd == 'fold_by_level':
        return 'fold_level:%s' % re.search(r'"level": (\d)', a).group(1)
    if cmd == 'toggle_bookmark':
        return 'toggle_bookmark'
    if cmd == 'clear_bookmarks':
        return 'clear_mark' if '"mark"' in a else 'clear_bookmarks'
    if cmd == 'insert_snippet' and 'xml-long-tag' in a:
        return 'wrap_tag'
    if cmd == 'run_macro_file':
        for k, v in (('Add Line Before', 'line_before'), ('Add Line.', 'line_after'), ('Delete Line.', 'del_line'),
                     ('Hard BO', 'del_to_start'), ('Hard EO', 'del_to_end')):
            if k in a:
                return v
        return None
    if cmd == 'auto_complete' and not ctx:
        return 'complete'
    if cmd in SIMPLE:
        return SIMPLE[cmd]
    if cmd in UNSUPPORTED:
        return UNSUPPORTED[cmd]
    return None

tests = []
report = []
seen = set()
for line in TABLE:
    f = [x.strip() for x in line.split('|')]
    if len(f) < 4:
        continue
    keys, cmd, args, ctx = f[0], f[1], f[2], f[3] == 'ctx'
    text = shortcut_text(keys)
    if cmd in NATIVE and cmd not in ('auto_complete',):
        report.append('native    %-28s %s' % (keys, cmd))
        continue
    if ctx and cmd not in ('run_macro_file',):
        report.append('context   %-28s %s' % (keys, cmd))
        continue
    cid = map_row(keys, cmd, args, ctx)
    if text is None:
        report.append('untested  %-28s %s' % (keys, cmd))
        continue
    if cid is None:
        report.append('MISSING   %-28s %s %s' % (keys, cmd, args))
        continue
    if cmd in ('undo', 'redo', 'cut', 'copy', 'paste'):
        continue
    if (text, cid) in seen:
        continue
    seen.add((text, cid))
    tests.append((text, cid))

# keys that are NOT in the original and must therefore do nothing
for text in ['Alt+C', 'Alt+Z', 'Alt+M', 'Alt+B', 'Ctrl+Alt+Shift+Z']:
    tests.append((text, '-'))

# the person's own Sublime bindings (Packages/User/Default (Windows).sublime-keymap)
import os, json
up = os.path.join(os.environ.get('APPDATA', ''), 'Sublime Text', 'Packages', 'User', 'Default (Windows).sublime-keymap')
if os.path.exists(up):
    try:
        raw = io.open(up, encoding='utf-8').read()
        raw = re.sub(r'(?m)^\s*//.*$', '', raw)
        raw = re.sub(r',(\s*[\]}])', r'\1', raw)
        for it in json.loads(raw):
            ks = it.get('keys', [])
            if len(ks) == 1 and 'context' not in it and it.get('command') == 'select_lines':
                parts = ks[0].lower().split('+')
                order = [m for m in ('ctrl', 'alt', 'shift') if m in parts]
                names = {'ctrl': 'Ctrl', 'alt': 'Alt', 'shift': 'Shift'}
                text = '+'.join([names[m] for m in order] + [KEYNAMES.get(parts[-1], parts[-1].upper())])
                tests.append((text, 'add_line_prev' if it.get('args', {}).get('forward') is False else 'add_line_next'))
    except Exception as e:
        print('user keymap not read:', e)

out = ["// Generated by tools/gen_keytests.py from the original's key map. Used only by --test-keys.",
       "// An id of \"-\" means the original has no such key, so nothing may run.",
       "pub const KEY_TESTS: &[(&str, &str)] = &["]
for sc, cid in tests:
    out.append('    ("%s", "%s"),' % (sc, cid))
out.append("];")
io.open('src/app/keytests.rs', 'w', encoding='utf-8', newline='\n').write("\n".join(out) + "\n")
io.open('tools/keymap_report.txt', 'w', encoding='utf-8', newline='\n').write("\n".join(report) + "\n")
print(len(tests), "shortcuts;", sum(1 for r in report if r.startswith('MISSING')), "original keys without a command")
