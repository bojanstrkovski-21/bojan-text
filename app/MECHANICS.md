# Bojan Text — mechanics sheet

Values read from the original program (`sublime_text.exe`, decompiled with the
built-in lifter — Ghidra's analysis failed on this file) and from the default
package it loads at run time (`Packages/Default.sublime-package`: settings files
and its Python command scripts). Every value is marked with where it came from;
"estimated" means it was looked for and not found.

## Status bar — sub_14036805e

Rules in the code, used by `selection_description()` in the rebuild:

* Empty selection → `"Line " + (line+1) + ", Column " + (col+1)` (strings "Line ", ", Column ").
* Column type comes from `selection_description_column_type` (default `"virtual"`,
  Preferences.sublime-settings). In virtual mode the loop over the line's characters
  adds 1 per char, and for a tab (char 9) `col += tab_size - col % tab_size`
  (the `idiv` / `ebx += ebp - edx` sequence).
* `show_line_column`: `"enabled"` (default) → long form; `"compact"` → `L:C`; `"disabled"` → nothing.
* One non-empty selection → `"N lines, "` prefix when it spans line breaks
  (N = breaks + 1), then `"1 character selected"` or `"<n> characters selected"`.
* Several selection regions → `"<n> selection regions"`; while searching →
  `"<i> of <n> matches"` / `"1 match"`; snippet fields → `"Field i of n"`.
  The rebuild shows "i of n matches" while the find bar is open.
* Indentation item, sub_1400eb0e2: `"Spaces: %d"` when translate_tabs_to_spaces,
  else `"Tab Size: %d"`, with the view's tab size (+0x34c).

## Copy / Cut — sub_14038dafa

* Enabled with an empty selection when `copy_with_empty_selection` is true; its
  default inside the code is `1` (the flag is set to 1 before the setting is read),
  and Preferences.sublime-settings also says `true`. With nothing selected the whole
  line is copied (the rebuild does the same; a copied whole line pastes above the
  current line).

## Wrap Paragraph — sub_14039217e and Default/paragraph.py

* Width = command argument `width`; else setting `wrap_width`; else the first entry of
  `rulers`; else **78** (`0x4e` in the code, `width = 78` in paragraph.py).
* The width is reduced by the width of the line prefix (comment / quote marker),
  measured with tabs as `tab_size` spaces.
* The rebuild: View ▸ Word Wrap Column is the `wrap_width` setting; the fallback is 78.

## Minimap — sub_140387134 (control setup) and sub_1403876e2 (mouse)

* Viewport colour default: the 64-bit constant `0x3f80000060444444` stored at +0x120 →
  colour bytes 44 44 44 60 = rgba(68, 68, 68, 96/255), followed by 1.0f.
  The rebuild draws the viewport box with exactly this colour.
* Mouse press inside the viewport box starts a drag that keeps the grab offset.
* Press outside the box with `minimap_scroll_to_clicked_text` (default true) scrolls to
  the clicked text; the centring uses `(bottom - top) * 0.5` (f64 0.5 at 0x1405aa1d8).
  The rebuild centres the clicked line in the editor.
* Other constants in the click handler: 0.1 (0x1405d8530) and 0.05 (0x1405c2ca8),
  used for the scroll animation (not reproduced; the rebuild scrolls immediately).
* `minimap_horizontal_scrolling` is read at setup (not reproduced).
* A minimap measure is computed as `(font line height + line_padding_top +
  line_padding_bottom) * 0.5` (f32 0.5 at 0x1405aa7a4). Its exact use was not
  confirmed, so the rebuild's minimap line height (2.6 px) stays **estimated**.

## Settings read by the view — sub_14037d6b4

The view reads `margin`, `fold_buttons`, `line_padding_top`, `rulers`, `wrap_width`,
`highlight_line`, `draw_indent_guides`, `caret_style`, `block_caret`,
`caret_extra_width` and `drag_text` (string references at 0x14037e441 … 0x14037f7b5).
Their defaults come from Preferences.sublime-settings:

| Setting | Original value | Used in Bojan Text |
|---|---|---|
| font_face / font_size (Windows) | Consolas, 11 pt (14.67 px) | same |
| tab_size | 4 | 4 |
| translate_tabs_to_spaces | false | false |
| wrap_width | 0 (= window width) | 0 |
| rulers | [] | [] |
| scroll_past_end | true | true |
| indent_guide_options | ["draw_normal"] | indent guides on |
| highlight_line | false | **true** (theming change, View menu toggle) |
| draw_minimap_border / always_show_minimap_viewport | false / false | same |
| hot_exit | "always" | unsaved text kept between runs |
| file_tab_style | "rounded" | rounded |
| default_line_ending | "system" | Windows (CRLF) for new files; detected for opened files |

## Commands from the original's scripts (Default.sublime-package)

* sort.py: Sort Lines is case-insensitive by default (`key=lambda x: x.lower()`),
  "Case Sensitive" uses plain sort; Permute Lines = reverse / unique / shuffle.
* transpose.py: empty selection inside a word swaps the two characters around the
  cursor; at the end of a word it swaps that word with the next word (or the previous
  one when there is no next word). Implemented in `textops::transpose`.
* sub_140388bec registers the built-in text commands (split_selection_into_lines,
  single_selection, indent, unindent, join_lines, start/stop_record_macro,
  fold_tag_attributes, …); macro recording is not offered in widget views.

## Tabs — sub_1400e3d5a (tab control properties and their defaults)

The function registers each property with a 64-bit float default (decoded from the
IEEE-754 bytes in the code):

| Property | Bytes in code | Value | Used in Bojan Text |
|---|---|---|---|
| `tab_width` | 0x4066800000000000 | 180.0 | tab maximum width 180 px |
| `tab_min_width` | 0x4048000000000000 | 48.0 | tab minimum width 48 px |
| `tab_height` | 0x4041800000000000 | 35.0 | tab bar height 35 px (was an estimated 36) |
| `connector_height` | 0 | 0.0 | — |
| `tab_overlap` | 0x4031000000000000 | 17.0 | (theme-dependent; not reproduced) |

Also read: `mouse_wheel_switch` (wheel over the tab bar switches tabs) and `spacing`.
Titles longer than the tab are cut off before the close button.

## Split panes — sub_14008f5e2 (layout parsing), sub_14004367c (session save)

* A layout is `{"cols": [...], "rows": [...], "cells": [[x1, y1, x2, y2], ...]}`
  (strings "rows", "cols", "cells" at 0x1406b5cc7 / 0x1406b6b0c / 0x1406b6b64). Every
  cell index must lie inside the column / row lists, otherwise the code reports
  `"invalid cell: "`. Each cell is one group (pane).
* The presets in Default (Windows).sublime-keymap (Alt+Shift+1…5, 8, 9):
  Single `cols [0,1]`; Columns 2 `[0,.5,1]`; Columns 3 `[0,.33,.66,1]`;
  Columns 4 `[0,.25,.5,.75,1]`; Rows 2 `[0,.5,1]`; Rows 3 `[0,.33,.66,1]`;
  Grid 4 = 2 × 2. The rebuild uses the same fractions (the 3-way layouts are
  0.33 / 0.66, not exact thirds).
* Ctrl+1…9 = focus_group 0…8, Ctrl+Shift+1…9 = move_to_group 0…8 (keymap).
* `remember_layout` (read at 0x1406b48a2 by sub_14004367c) defaults to **false**: the
  layout is only written to the saved session when it is on, so the rebuild starts with
  a single pane each time. The session also stores `distraction_free`, `side_bar_width`,
  groups / sheets, buffers, `selected_group`, folders, expanded folders and the project.

## Find panel — sub_140070bdd (saved find options)

Options saved with the find history: `in_selection`, `regex`, `case_sensitive`,
`whole_word`, `reverse`, `wrap`, `highlight`, `preserve_case`, `show_context`,
`use_buffer2`, `use_gitignore`, `scrollbar_highlights` (+ `find_history`,
`replace_history`). The rebuild offers regex, case sensitive, whole word, wrap around
(default on), in selection and highlight matches (default on); whole word wraps the
query in `\b…\b`. `find_selected_text` (default true) fills the find box from the
selection when it opens.

## Find in Files results — sub_140067264, sub_140068cc4, sub_140068eaa, sub_140069544, sub_140069d7a

The results view is a text view named "Find Results" (syntax
`Packages/Default/Find Results.hidden-tmLanguage`, tag `find_in_files:output`) with
`line_numbers` off, `scroll_past_end` on, `detect_indentation` off, and the regexes
`result_file_regex = ^([^ \t].*):$` and `result_line_regex = ^ +([0-9]+):` (used to jump
to a result). The text, as written by the code (rebuilt in the Find Results panel):

1. Header (sub_140068cc4): `Searching <N> files for "<query>"`, then, if regex / case
   sensitive / whole word are set, ` (regex, case sensitive, whole word)`, then a newline.
2. For each file with matches (sub_140068eaa): `<path>:` newline; each hit as
   `" %4d"` (line number, width 4) followed by `": "` and the line text (context lines
   use two spaces instead of `": "`); a blank line after the file. A binary file shows
   `<path>:` / `    <binary>`; failures show `ERROR: Unable to open file`,
   `File too large, skipping`, `ERROR: Regex complexity too high searching file`,
   `ERROR: Regex exhausted stack searching file`.
3. Summary (sub_140069544): `<n> matches` (or `1 match`), then ` across <m> files` or
   ` in 1 file`; before it `Cancelled!` when stopped, or `Reached maximum result size.
   Check "find_in_files_max_result_size".`; ` error suppressed` / ` errors suppressed`
   when `find_in_files_suppress_errors` is on.
4. Per-file counting (sub_140069d7a): total matches += the file's hits; files with matches
   += 1; the messages `Unable to open …`, `skipping binary file: …`,
   `Regex exhausted stack searching …`, `Regex complexity too high searching …` are
   reported for files that failed. With nothing to show the code says `No find …`
   (results); sub_140074d8c appends ` (%d files)` to the window title for searches over
   2 or more folders.
The rebuild shows the header, per-file blocks and summary in exactly this layout
(binary / error blocks are not reproduced: such files are skipped).

## View settings loaded per file — sub_14034676c (and its twin sub_14036aadb)

The function reads, in this order: `syntax`, `fallback_encoding`, the `word_*` and `sub_*`
setting groups, `spell_check` + `dictionary` (default
`Packages/Language - English/en_US.dic`, read from the package when spell check is on),
`match_brackets_parens`, `match_brackets_` (square), `match_brackets_braces`,
`match_brackets_angle`, `auto_indent`, `smart_indent`, `indent_to_bracket`,
`trim_automatic_white_space`, `translate_tabs_to_spaces`, `use_tab_stops`, `tab_size`,
`default_line_ending`, `default_encoding`, `trim_trailing_white_space_on_save`,
`trim_only_modified_white_space`, `ensure_newline_at_eof_on_save`, `fold_style`.

* The four bracket flags are packed into one number: parens + square·2 + braces·4 +
  angle·8 (stored at +0x81c); the defaults (Preferences.sublime-settings) are on, on, on, off.
* `tab_size` is clamped to the range 1 … 0x400 (1024) after it is read.
* `trim_trailing_white_space_on_save` accepts `"none"` (0), `"all"` (1) and `"not_on_caret"`
  (2) (a boolean also works); `trim_only_modified_white_space` starts as true;
  `ensure_newline_at_eof_on_save` starts as false.
* `default_line_ending` / `default_encoding` are applied to new files only.

## Spell check — sub_14034676c, Preferences.sublime-settings, Language - English package

* `spell_check` default **false**; `dictionary` default `Packages/Language - English/en_US.dic`
  (the package also has `en_GB`); Hunspell `.dic` + `.aff` files (ISO-8859-1), 53 235 base
  words for en_US. The rebuild expands the affix rules (PFX / SFX, with cross-product) into
  131 212 words and forms and checks case like Hunspell (Capitalized and ALL CAPS fall back
  to the lower-case entry).
* Which text is checked is the default `spelling_selector`: `markup.raw`,
  `source string.quoted - punctuation - meta.preprocessor.include`,
  `source comment - source comment.block.preprocessor`, and everything outside
  `source, constant, keyword, storage, support, variable, markup.underline.link, meta.tag`
  (so plain text and Markdown prose, comments and strings in code, never the code itself).
* View ▸ Spell Check = F6, Next / Prev Misspelling = Ctrl+F6 / Ctrl+Shift+F6,
  View ▸ Dictionary lists the dictionaries found.

## Auto-pairing — Default (Windows).sublime-keymap ("Auto-pair …"), `auto_match_enabled` true

* Quotes `"` and `'`: pair when the text after the cursor starts with a tab, space, `)`,
  `]`, `}`, `>` or the line end, and the text before does not end with the quote, a letter,
  a digit or `_`; typing the closing quote in front of the same quote moves over it.
* `(` and `[`: pair when what follows is a tab, space, `)`, `]`, `;`, `}` or the line end;
  `{`: the same without `;`. `)`, `]`, `}` in front of the same character move over it.
* With a selection, an opening character wraps it (the selection stays inside).
* Backspace between a just-typed pair (`()`, `[]`, `{}`, `""`, `''`) deletes both
  (macro "Delete Left Right").
* Not reproduced: the scope conditions (`eol_selector`, `punctuation.definition.string.begin`)
  and the `wrap_block` variant of `{`.

## Enter and Tab — Default (Windows).sublime-keymap

* Enter inserts a newline; with `auto_indent` (default true) the new line copies the
  indent; with `trim_automatic_white_space` (true) a whitespace-only line is emptied.
  When `{` is directly before the cursor and `}` directly after it, the macro
  "Add Line in Braces" runs (blank, indented line between the braces).
* Tab, last matching rule wins: multi-line selection → indent; empty line with
  auto_indent → reindent; snippet trigger before the cursor → expand_snippet;
  `tab_completion` (true) with a word before the cursor → completion (commit when there
  is exactly one candidate); else insert a tab.
* After two letters of a word, a short list of matching words from this file and
  snippet triggers appears under the caret. Up and Down move the highlight. Tab or
  Enter inserts it. Escape closes it. Ctrl+Space still opens the full list.
* Shift+Tab: unindent when only whitespace precedes the cursor or the selection spans
  lines, otherwise insert a tab.
* Ctrl+Shift+A = expand_selection "smart", or "tag" only where the selector
  `(text.html, text.xml) - source` matches; Ctrl+Shift+Space = scope; Ctrl+L = line;
  Alt+L = previous line; Ctrl+M = move to brackets; Ctrl+K, Ctrl+] = reindent one line.

## Color schemes and themes

* sub_14017b513 reads `color_scheme`; for `"auto"` it switches to the `dark_` or
  `light_` prefixed key. Defaults: Mariana (dark) and Breakers (light).
* sub_140173198 parses colour expressions: rgb, rgba, hsl, hsla, blend, blenda, alpha,
  lightness, saturation, min-contrast. Bojan Text implements the same set
  (`min-contrast` is ignored).
* Mariana background hsl(210, 15%, 22%); Default Dark base hue hsl(215, 10%, 50%).

## Packages, plugins, language servers

* `*.sublime-syntax` (0x1406b3c1a, sub_14033c950) and inheritance
  ("extends must be a path to a .sublime-syntax file", sub_140317f6c).
* No language-server code in the program (no "LSP" / "textDocument" strings); that
  comes from the Python LSP package. Bojan Text has its own LSP client.

## Menus and key bindings

* Menu bar from Default.sublime-package / Main.sublime-menu, same items and order;
  labels, shortcuts and greyed-out states were checked against the person's screenshots
  of the original's menus (e.g. Join Lines = Ctrl+Shift+J, Expand Selection =
  Ctrl+Shift+A, Expand to Scope = Ctrl+Shift+Space, Quick Switch Project =
  Alt+Shift+P, Next / Previous Modification = Ctrl+. / Ctrl+,, View items read
  "Hide Minimap" / "Hide Tabs" / "Hide Status Bar" / "Hide Menu").
* Split panes follow the original's View ▸ Layout (Single, Columns 2–4, Rows 2–3,
  Grid 4 = Alt+Shift+1…5, 8, 9), Groups (New Group Ctrl+K Ctrl+Shift+Up, Close Group
  Ctrl+K Ctrl+Down, Max Columns 1–5), Focus Group (Ctrl+1…) and Move File to Group
  (Ctrl+Shift+1…); File ▸ Split View opens a synced copy in the next group.
* The syntax chooser opens as a narrow list just above the syntax name in the status
  bar (the original's popup), with a check mark on the current syntax.
* Items needing code folding, soft undo or the inline diff are shown greyed out with
  the reason.

## Multiple cursors and the key map

* The original's key map (Default (Windows).sublime-keymap in Default.sublime-package, 353
  bindings, copied to tools/original_keymap.txt) is the list the app is tested against:
  `--test-keys` presses every shortcut shown in the menus plus the extras (Ctrl+Alt+Up/Down,
  Alt+Shift+Up/Down, Ctrl+Shift+T, F7, Ctrl+F4, Alt+Shift+O, Ctrl+Shift+Backspace/Delete,
  Ctrl+;, Ctrl+Shift+I, Ctrl+Shift+F3, Ctrl+0, Alt+1…9) and writes shots/keytest.txt
  (159 tested, 0 failed).
* Split into Lines (Ctrl+Shift+L): one selection per line of the selection (corrected below, read with Ghidra).
  Add Previous / Next Line (Ctrl+Alt+Up/Down, Alt+Shift+Up/Down): a cursor in the same
  column on the line above / below. Quick Add Next (Ctrl+D), Quick Skip Next
  (Ctrl+K Ctrl+D), Quick Find All (Alt+F3), Select All Bookmarks (Alt+F2), Ctrl+click adds a
  cursor, Escape or a plain click goes back to one (single_selection).
* With several cursors typing, Backspace/Delete (also by word), Enter (keeps each line's
  indent), Tab, arrows, Home/End, Ctrl+arrows, copy / cut / paste (one piece per cursor when
  the counts match) and Permute Selections (Sort, Reverse, Unique, Shuffle) act on every cursor.
* Alt+0 only works inside the original's list panels (a context rule), not on tabs: Alt+1…8 focus tab 1…8, Alt+9 the last tab,
  Ctrl+0 focuses the side bar (Reset Size has no key).
* Cannot be done in this build: code folding (no fold support in the text box), soft undo
  (undo is the text box's own), tab multi-select, inline diff gutter markers.

### Decompiled for the multi-cursor commands (this session)

* `split_selection_into_lines` is registered by the command table at 0x140388bec (string at
  0x1406b7304, next to `single_selection` and `toggle_...`) and runs in 0x14035fc1e. It walks
  every selection (24-byte regions: start, end, remembered column) and builds a new region list;
  each region it builds gets the remembered column -1.0 (0xBFF0000000000000), i.e. "no remembered
  column", so Up/Down after the split starts from the cursor's own column (the app does this:
  new cursors have no stored column). If the result is empty it puts back the first original
  region; afterwards it clears a view flag (+0x4dc) and installs the list as the selection.
  Where exactly each piece starts and ends comes from a per-character flag word (0x140357d04 ->
  0x140359742, newline is character 10); that part was later read with Ghidra (see "Read with Ghidra" below).
* `find_under_expand` and `find_under_expand_skip` (Quick Add Next and Quick Skip Next) share
  one function, 0x14006fd7c (strings 0x1406c18cd / 0x1406b9a03). It first checks whether every
  selection is empty (0x140362a10) and, if so, expands each to the word under it
  (0x14035c60a) before searching; then it switches off four of the find panel's options
  (in-selection, regex, whole word, wrap flags at +0xe0, +0xb8, +0x158) and turns one on (+0x248),
  searches forward from the last region for the same text, and adds the match as a new region.
  The skip variant first removes the last region (0x14006cdd4) and then adds the next match.
  The app does the same: empty selection becomes the word, the next match is added after the
  last cursor, the skip variant drops the last cursor first.
* Both commands scroll the new region into view (0x14035568c with mode 7).

### Key map is the original's, nothing invented

* Every shortcut now comes from the original's own key map (Default (Windows).sublime-keymap,
  read from Default.sublime-package, copied to tools/original_keymap.txt). The key tests are
  generated from that file (tools/gen_keytests.py): each binding is pressed as written there and
  must run the matching command (190 pressed, 0 failed); tools/keymap_report.txt lists the rows
  the text box handles itself (arrows, Home/End, copy/paste, Enter/Tab rules) and the few without a command.
* Removed because the original has no such key: Alt+C (colour picker), Alt+Z (word wrap), Alt+M and
  Alt+B (markdown preview) and Alt+Shift+Up/Down (the original's Add Previous / Next Line is
  Ctrl+Alt+Up / Ctrl+Alt+Down). Those commands stay in the menus and the command palette.
* Added because the original has them: Ctrl+U / Ctrl+Shift+U (soft undo / redo, run as undo / redo),
  Ctrl+5…9 and Ctrl+Shift+5…9 (focus / move to group), Insert, Ctrl+Shift+[ / ], Ctrl+K Ctrl+0…9 / J / T /
  / ; and Ctrl+J Ctrl+Up / Left / Right: these are caught so the text box does not misread them, and
  say in the log that folding, overwrite mode, the inline diff or tab multi-selection isn't available yet.

### Decompiled for cursor movement (this session)

* The `move` command (Left/Right/Ctrl+Left …) is 0x14038bae2 (its key-name check is 0x14038b692).
  It reads `forward`, `extend` and `by`, where `by` is one of characters, stops, words, wordends /
  word_ends, wordboundaries / word_boundaries, subwords, sub_begin / sub_end, line_boundaries,
  lines, wholelines, pages; each goes to its own routine: characters 0x140359498, words 0x14035a1de,
  word_ends 0x14035a2fc, word_boundaries 0x14035a41a, subwords 0x14035a538, lines 0x14035aa15,
  pages 0x14035b1ca. Up/Down read `move_to_limit_on_up_down`.
* "words" (Ctrl+Left) and "word_ends" (Ctrl+Right) share one stop search (0x140359f2c) and differ only in
  the stop mask: words = 0x14c1, word_ends = 0x28c2. Both walk every selection and keep its
  remembered column. The mask bits come from the per-position flag word of 0x140359742:
  0x1 / 0x2 word begin / word end, 0x400 / 0x800 punctuation begin / end, 0x40 / 0x80 empty line / line end
  (newline is character 10), 0x1000 an opening bracket ( { [ follows, 0x2000 a closing bracket ) } ] precedes.
  So Ctrl+Left stops at word beginnings, punctuation beginnings, line boundaries and before an opening
  bracket; Ctrl+Right at word ends, punctuation ends, line ends and after a closing bracket.
  Bojan Text now uses exactly these stops for Ctrl+Left / Ctrl+Right (and with Shift), for one cursor
  and for several (multi::stop_left / stop_right; a test walks "foo(bar) baz" both ways). Only the
  meaning of 0x40 (empty line) is inferred.
* scroll_lines (Ctrl+Up / Ctrl+Down) is a class only (`scroll_lines_command` at 0x14072c0b0, amount 1.0 / -1.0
  from the key map); the pixel step was not recovered.

### Decompiled for undo (this session)

* Undo history lives in each view as two lists: the undo stack at view offset +0x3f8 and the redo
  stack at +0x438. The session writer 0x1400445fe and the loader 0x1400f1752 store them as
  `undo_stack` and `redo_stack` (each cut to at most 0x20000 = 131072 bytes by 0x14034586c) only when the
  setting `remember_undo_history` is on; the loader also stores the file's size and write time
  (`file_size`, `file_write_time`) so a stale history is not reused.
* `soft_undo` and `soft_redo` are command classes (type names 0x14072c170 and 0x14072c1a0, plain `undo`
  is 0x14072c110) with no string references; their run routine is reached only through a virtual
  table and was not located (unknown unk_ added). The key map (Default (Windows).sublime-keymap) binds them to
  Ctrl+U and Ctrl+Shift+U, and Edit ▸ Undo Selection holds them.
* Bojan Text keeps one snapshot (text and selection) for every edit and every selection change of a
  file, up to 1000, so Soft Undo goes back exactly one small step. It does not save the history in the
  session, and it does not use the original's 131072-byte limit. Those two are not built.

### Read with Ghidra (Deep engine now works): multi-cursor and undo commands

* The command table 0x140388bec registers every command as a class whose name Ghidra shows
  (`select_lines_command`, `soft_undo_command`, `split_selection_into_lines` …). The table of a class has its
  run routine in slot 4 (offset 0x20) and `apply(view, args)` in slot 11 (offset 0x58).
* **Split Selection into Lines** (0x14035fc1e). Not bare cursors:
  * if any selection spans more than one line, every selection is cut at each newline (0x1403522e9) into one
    selection per line holding that line's text (empty lines give an empty selection; the text after the last
    newline is kept only if it is not empty); the person presses End or Home to get plain cursors;
  * if every selection sits inside one line, each is cut into words (flags of 0x140357d04: word begin / word end);
  * the new list replaces the old selections; if nothing results, one cursor at the start of the first selection.
  All new selections get the remembered column -1.0 (0xBFF0000000000000). Bojan Text now does exactly this
  (multi::split_into_lines; tests `split_and_type`, `split_one_line_into_words`). Before, it put a cursor at the end of
  each line, which is why typing and Home/End behaved differently from Sublime.
* **Add Next / Previous Line = select_lines** (apply 0x14038c63e reads `forward`, default true, then 0x14035afaa):
  every selection gets a new caret one line down (forward) or up, at the remembered column, taking the far end of a
  non-empty selection (end going down, start going up); the carets are added to the existing selections and the last
  / first one is scrolled into view (mode 4). Bojan Text now adds a caret for every selection, not only the
  outermost (multi::add_line, test `add_line_adds_to_every_selection`).
* **Soft Undo** (run 0x14038d08e → 0x140362dbc → 0x14034b6b6, one step 0x14034b8be): does nothing when the buffer is
  read-only or still loading (flags +0x2b0, +0x2a4); otherwise pops exactly one record (0x68 bytes: edits and the
  selection) of the undo stack that Ctrl+Z uses and pushes it on the redo stack, then scrolls the selection into
  view (mode 5). The app keeps its own snapshot per edit or selection change.
* **Key map loading**: Sublime reads every `Default.sublime-keymap` (and the platform file) through 0x14016148e /
  0x1401614d6 and reloads them whenever any `*.sublime-keymap` file changes (0x140101e2c sets the reload flag,
  0x140101bba runs `reload_key_bindings_callback`; the same for `*.sublime-mousemap` and `Main.sublime-menu`).
  Bojan Text now checks the person's key map file every 2 seconds and reloads it when it changed
  (userkeys::reload_user_keys).

### The person's own Sublime key bindings

* The person's Sublime Text has its own key map (Packages/User/Default (Windows).sublime-keymap in
  Sublime's data folder, %APPDATA%\Sublime Text): Shift+Alt+Up / Shift+Alt+Down run `select_lines` (add a cursor on the
  line above / below; the original's own default is Ctrl+Alt+Up / Down). Bojan Text reads that file when it starts
  (single-key bindings without a context only, about 40 common commands) and these keys win over the defaults, as
  in Sublime; the menu shows the person's key. `--test-keys` includes them.
* With several cursors the keys must match exactly: Alt+Shift+Down used to be taken as plain Shift+Down (select
  the next line) while several cursors were active.
* Build setup (found while checking this): the linker line in `.cargo/config.toml` must stay (`linker = "rust-lld"`);
  without it the program crashes at start-up. A full path to the linker there breaks every build as soon as
  Rust's folder moves (it moved to D:\dev-tools), so it is now given by name.

## Estimated (looked for, not found)

* Minimap line height 2.6 px, character width 1.15 px, panel width 110 px.
* Status bar 26 px, side bar default 220 px, first window 1280 × 800 (the tab bar height is
  now read from the code: 35 px).

### The person's own Sublime preferences (PLAN.md step 2)

* `Packages/User/Preferences.sublime-settings` in Sublime's data folder is read at start and again whenever it changes
  (checked every 2 seconds, like Sublime reloads its settings). Used: `font_face` (the family's Regular file in
  the Windows font folders), `font_size` (points x 96 / 72, as in mechanics.json), `line_padding_top` + `line_padding_bottom`,
  `highlight_line`, `word_wrap` (also the text "false"), `tab_size`, `translate_tabs_to_spaces`, `rulers`, `file_tab_style`
  (square / plain / rounded) and `color_scheme` (found in the loose package folders, or after the package scan).
  What is set in that file wins over Bojan Text's own stored choice. The other settings are not used yet.

### Look of the chrome, measured from reference/ (PLAN.md step 1)

* Pixel samples of `reference/Capture.PNG` (the person's Sublime, scheme rsms-dark, theme Default Dark): menu bar y 34-56
  (22 px, #2b2b2b), tab bar y 56-88 (32 px, #414141), editor background #121212 (= hsl(0,0%,7%) of the scheme), status bar
  y 801-823 (22 px, #2e3238 = hsl(215,10%,20%) = Default Dark `ui_bg`). The tab bar is the scheme background with 20 % white,
  the menu bar the background with about 10.5 % white. Side bar colour hsl(215,10%,15%) is from the theme file (the picture has the side bar hidden).
* Pop-up menus (`reference/02-edit-02.png`): background #2b2b2b, hovered row #414141, rows 22 px, label at +34 px, shortcut
  ends 20 px before the right edge, widest label + 40 px + widest shortcut gives the width (Edit menu 336 px), separator
  line #808080, text white, disabled #6d6d6d, label font about 13.75 px (the widest label is 157 px wide), square corners.
  The tab height setting read from code (35, 0x1400e3d5a) is not what is drawn: 32 px.

### Folder tree of the side bar (attachments/picture-2.png, measured)

* FOLDERS heading bold #e6e6e6; rows 20 px; triangle and folder icon #64676a (icon 15 x 11 px with a small tab, 9 px right of the triangle);
  label #ccc 31 px right of the triangle; 12 px indent per level; folders first, then files; the root folder (Documents) is open with a down triangle.
  The side bar scrolls with 7 px bars (thumb #5f6264, track #373b3e). The title bar reads "untitled • (folder) - Sublime Text".
* Code Folding menu (reference/02-edit-07.png): Fold, Unfold, Unfold All, separator, Fold All, Fold Level 2-9, separator, Fold Tag Attributes. Bojan Text shows the same
  items and shortcuts but greyed (folding itself is not built yet: PLAN.md step 4d).

### Folding and scroll bars (PLAN.md step 4d)

* Foldable region = a line followed by more deeply indented lines (blank lines ignored), ending at the last such line, so a closing brace on the indent of the first line stays visible
  (reference/02-edit-07.png menu; behaviour checked against the person's description of Sublime, syntax-based regions are not built). Fold All = fold_by_level 1.
* Scroll bars: 7 px wide, square; side bar track #373b3e / handle #5f6264, text view handle #535353 (attachments/picture-1.png, picture-2.png).
* Title: "untitled • (Documents) - Sublime Text (UNREGISTERED)" in the pictures; Bojan Text writes "file • (folder) - Bojan Text".

## Scrolling and Page Down (reference/before one scroll.PNG, after one step scroll.PNG, page down once.PNG)
- One mouse-wheel notch scrolls 3 lines (3 x 23 px row pitch).
- Page Down / Page Up move the caret by (visible lines - 1), keeping the column; the view only follows when the caret leaves it.

## Tab bar buttons (reference/Capture.PNG, attachments/picture-1.png)

The scroll arrows sit at the left of the tab bar. The new-file button and the open-file list sit at the right
(mechanics.json "tab details": + is #7a7a7a, the drop-down arrow is #b3b3b3). This is layout from the pictures,
not a number found in a function.

## Settings window

Preferences ▸ Settings and Preferences ▸ Key Bindings open one window. Shortcut changes are stored as
`key_overrides` in Bojan Text's own settings and win over both the built-in map and the person's Sublime
keymap. They are not written into Sublime Text. No function address: this window is something the person
asked to add, and the original edits key bindings as a JSON file instead.
