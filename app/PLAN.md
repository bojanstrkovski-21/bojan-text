# Bojan Text: what is not done right yet, and the plan to fix it

Written 2026-11-20. Updated 2026-11-26.

The four-step list (safety net, pictures of your Sublime, your preferences, build and test) is marked
done. Step 0 finished on 2026-11-20. The pictures and your Sublime preferences (steps 1 and 2) are in.
The editor has moved on past that list.

Section A is the gap list as it was written on 2026-11-20. Section D is what has been finished since.
Everything below was checked against the original (`sublime_text.exe` 4.x, its `Default.sublime-package`,
the person's own Sublime folder in `%APPDATA%\Sublime Text`) and against the Bojan Text source.

## A. What is not done right (found by comparing)

### A1. The person's own Sublime setup is mostly ignored
* Only the key map (`Packages/User/Default (Windows).sublime-keymap`) is read. The person's
  `Preferences.sublime-settings` is not: `color_scheme: rsms-dark`, `font_face: JetBrains Mono`,
  `font_size: 13`, `font_options: no_calt`, `line_padding_bottom: 1`, `highlight_line: false`,
  `file_tab_style: square`, `show_tab_close_buttons: true`, `fold_buttons: false`, `word_wrap: false`.
  Bojan Text starts with its own "Bojan Night" colours, its own font and rounded tabs instead.
* The person's theme package `sublime-theme-rsms` (rsms-adaptive.sublime-theme, rsms-dark / rsms-bright /
  rsms-dark-mono colour schemes) is in their Packages folder; `.sublime-theme` files are not loaded at all.
* JetBrains Mono is installed on the PC (several families) but the font setting is not matched by name.

### A2. Settings: 205 settings in the original, about 25 in Bojan Text
Not honoured at all (examples, from the original's `Preferences.sublime-settings`): `draw_white_space`,
`draw_indent_guides` detail, `match_brackets*`, `match_selection`, `match_tags`, `caret_style`, `block_caret`,
`trim_trailing_white_space_on_save`, `ensure_newline_at_eof_on_save`, `default_encoding`, `fallback_encoding`,
`default_line_ending`, `auto_complete*` (15 keys), `word_separators`, `find_*` limits, `close_find_after_*`,
`scroll_speed`, `scroll_context_lines`, `move_to_limit_on_up_down`, `shift_tab_unindent`, `indent_to_bracket`,
`smart_indent`, `use_tab_stops`, `show_encoding`, `show_line_endings`, `show_indentation`, `show_syntax`,
`show_full_path`, `reload_file_on_change`, `save_on_focus_lost`, `open_tabs_after_current`, `hot_exit_projects`,
`remember_layout`, `ui_scale`, `sidebar_on_right`, `highlight_modified_tabs`, `hide_new_tab_button`, `mini_diff`.
(The list is overstated for the ones Bojan Text keeps under another field name; step 2 sorts that out.)
There is no Settings window and no key-bindings editor yet (the person asked for both, VS Code / Zed style).

### A3. Keys that still differ from the original
* Native text-box keys that are not Sublime's: Alt+Left/Right (sub-word moves), Home/End and Shift versions,
  Page Up/Down, Ctrl+Up/Down scroll step, Insert (overwrite mode), Ctrl+Z / Ctrl+Y history grouping.
* Not available at all (caught, only a log message): code folding (Ctrl+Shift+[ / ], Ctrl+K Ctrl+0…9 / J / T),
  overwrite mode, inline diff, tab multi-selection (Ctrl+J chords), hexadecimal encoding.
* Context-dependent rows of the key map (find panel Enter / Alt+Enter, auto-complete Tab / Enter, snippet fields,
  Escape layers) are only partly done and are not tested.
* `--test-keys` proves "this key runs this command id", not that the command then does what Sublime does.

### A4. Mouse
The original's mouse map (Default (Windows).sublime-mousemap) has: Ctrl+wheel = zoom, back / forward mouse
buttons = previous / next tab, wheel over the tab bar = previous / next tab, right click = context menu.
None of these exist. Column selection (Shift + right or middle drag), drag-and-drop of text, and the editor
context menu are missing.

### A5. Menus
* Encodings: the original lists 36 (+ hexadecimal) in "Reopen with Encoding" / "Save with Encoding"; Bojan Text has 5.
* Missing items: Reopen File as Image / as Text, Install Package Control, Help ▸ Check for Updates / Indexing
  Status / Enter License / Report a Bug (these last ones need a decision: hide or explain).
* 11 items are greyed out (folding ×5, tab selection ×6).

### A6. Editing details
* Status bar with several selections: the original prints "N selection regions (sum=…)"
  (string at 0x1406ca53c, code 0x14036805e); Bojan Text still prints the primary selection only.
* Several cursors: no remembered column (the original keeps a pixel column per cursor, -1.0 = none),
  paste with several cursors only works when counts match, no Ctrl+click removal, no select-across-groups.
* Word movement stop classes are only approximated (empty-line bit 0x40 is inferred from 0x140359742).
* Undo: Soft Undo keeps its own snapshots instead of the original's records; undo history is not saved with the
  session (`remember_undo_history`, 128 KB limit, 0x1400445fe / 0x1400f1752).
* Quick Add Next ignores the find-option reset the original does (0x14006fd7c).

### A7. Looks are unverified
No picture of the running original was ever captured (open question unk_ac595143d331d62f). Six values in
`mechanics.json` are guesses: minimap line height and width, status bar height, side bar width, first window size,
default highlight-line choice. Tab sizes are from the code (35 / 48 / 180 px) but never compared on screen.

### A8. Build and safety problems found today
* The program crashed on start after Rust's folder moved: the linker line in `.cargo/config.toml` is fragile
  (fixed today, but nothing guards it; a wrong edit brings the crash back).
* A running Bojan Text locks `target\debug\bojan_text.exe`, so builds fail until it is closed or renamed.
* A debug build is 380 MB and takes ~10 minutes to build from scratch; there is no release build or installer.
* syntect prints "regex string should be pre-tested" panic messages on stderr for some Sublime syntaxes
  (caught, but noisy and the file loses highlighting).
* An empty folder `tools/scratch` and old `tools/patch*.py` scripts are still in the project.
* Only 19 unit tests exist; nothing tests the editor behaviours above automatically.

### A9. Smaller things
* Syntax chooser (status bar), View ▸ Syntax menu and Set Syntax palette use three different filters.
* ActionScript syntax fails to load (too many scopes) – 208 of 209.
* The language-server client has never been tried against a real server (none installed).
* Spell check, build systems, snippets: working but only checked on a few files.

## B. The plan (in this order; each step ends with build + tests + `rebuild_check` + a screenshot or test log)

**Step 0 – Safety net (small).** Lock the linker settings with a comment + a build check script; make the build
tolerate a running exe (build to a separate folder and copy); remove `tools/scratch`, move the old patch scripts to
`tools/old/`; silence / pre-test the syntect regex panics; add a `cargo test` for every pure editing function.
*Done when:* a clean checkout builds and runs, and tests cover multi-cursor, word stops, undo and key mapping.

**Step 1 – See the original (small, needs your OK).** Capture the running Sublime Text with `native_window_capture`
(window, menus, a split layout, the find panel) using your own settings and files; save the pictures in `capture/`.
Measure tab bar, side bar, status bar, minimap, gutter, padding from them and replace the six guesses.
*Done when:* `mechanics.json` has no "estimated" values and a side-by-side screenshot is saved.

**Step 2 – Your settings (medium).** Build one settings table from the original's 205 defaults
(default → platform → `User/Preferences.sublime-settings`, re-read when the file changes like the key map).
Apply what already exists in Bojan Text (font face / size / options, line padding, colour scheme, highlight line,
word wrap, tab style, close buttons, fold buttons, tab size, rulers, trim / newline on save, encodings, scrolling).
Load `.sublime-theme` files from your packages (rsms) for tab / side bar colours.
*Done when:* starting Bojan Text with your Sublime folder looks like your Sublime (compare with Step 1 pictures).

**Step 3 – Settings window and key-bindings window (medium).** A simple window like VS Code / Zed: search box,
grouped settings, toggles / number boxes / drop-downs, "reset to default", writes `User/Preferences.sublime-settings`.
A key-bindings window: list of all bindings (original + yours), click to record a new key, conflicts shown,
writes `User/Default (Windows).sublime-keymap` in Sublime's format.
*Done when:* a change in the window changes the app at once and the file is valid for real Sublime.

**Step 4 – Keys and editing parity (large; split in four sub-steps, each tested).**
4a Cursor movement: own handlers for Home/End, Page Up/Down, Alt+Left/Right sub-words, Ctrl+Up/Down scroll step,
   Insert overwrite, using the decompiled `move` rules (0x14038bae2 and the routines it calls).
4b Multi-cursor: remembered column, status bar "N selection regions (sum=…)", paste rules, Ctrl+click removal,
   column selection by mouse, Quick Add Next option reset.
4c Undo: record-based undo / soft undo as in 0x14034b8be, `remember_undo_history` with the 128 KB limit.
4d Folding: fold / unfold / fold level / fold tag attributes with the gutter buttons (`fold_buttons` setting).
*Done when:* each key in the key map either behaves like the original in a test or is listed as not possible.

**Step 5 – Mouse and menus (medium).** Mouse map (zoom, back / forward buttons, tab wheel, context menu,
drag text); 36 encodings via a proper encoding crate (+ hexadecimal view); missing menu items or an explicit
"not available" decision for each; greyed items enabled by 4d / tab selection.

**Step 6 – Context rows and panels (medium).** Find panel keys and options exactly as in the key map's context
rows (replace / in-selection / preserve case / highlight), auto-complete rules (Tab, Enter, cycle), snippet fields,
Escape layers; test each with the key-test harness extended to assert the resulting text, not just the command id.

**Step 7 – Release and last audit (small).** Release build, optional installer, one more full comparison of
menus, settings, keys and mouse against the original with a written result, update `MECHANICS.md`, close or
re-open every open question.

## C. Order of importance (my suggestion)
1. Step 0 and Step 1 (so every later change can be checked against a picture, not a guess).
2. Step 2 (your own look and feel; biggest visible gain).
3. Step 4a / 4b (the keys you keep testing).
4. Step 3, then 5, 6, 4c, 4d, 7.

Steps 0, 1 and 2 have been started. Later sessions continued past this list (see section D).

## D. Progress

You asked for every function of Sublime Text 4 "to the letter". That is now the goal of the whole plan, and
`COVERAGE.md` (made by `tools/coverage.py`) is the checklist: every menu item, palette entry, setting and key
binding of the original with what Bojan Text has. First numbers: menu items 202 of 323 found, palette entries
43 of 111, settings 32 of 205 (key bindings: 353 rows, all with a command except 9). Every row has to end as
"same as the original, tested" or "cannot be done, and why" before Step 7 is closed.

* **Step 0 – done (2026-11-20):** the linker settings are protected by a test and by `tools/build.ps1`
  (which also builds while a copy is running); the expected syntect panic messages are no longer printed;
  old patch scripts moved to `tools/old/` (all but the newest, again on 2026-11-25); `tools/scratch` removed; 26 unit tests (multi-cursor, word stops, text operations, folding, key-file reading, linker guard, soft undo history, Page Up/Down column rules) plus `--test-keys` (190 shortcuts). Step 0 is complete (2026-11-26).
* **Step 1 – waiting for you:** capturing the original needs to start or read your running Sublime window, which was
  declined. Instead, put pictures of your Sublime (main window, a split layout, Find panel, a menu open) in
  `reference/` and I will measure from them.
* **Step 2 – started and working:** your `Preferences.sublime-settings` is read at start and whenever it changes:
  font (JetBrains Mono found by name), size (13 pt = 17.33 px), line padding, highlight line, word wrap,
  tab style (square), tab size, rulers, tabs-to-spaces and colour scheme `rsms-dark` from your own package folder.
  Still to do in Step 2: the rest of the 205 settings and the rsms `.sublime-theme`.

* **Step 1 – done with your pictures (2026-11-24):** `reference/` holds 32 pictures of your Sublime (main window and every menu).
  Measured from them and built in: menu bar 22 px #2b2b2b, tab bar 32 px #414141, status bar 22 px #2e3238, pop-up menus #2b2b2b
  with 22 px rows, text 34 px from the left and shortcut 20 px from the right, #414141 hovered row, grey #808080 separators,
  white 13.75 px text, grey #6d6d6d disabled items, square corners, no shadow; the scheme `rsms-dark` is now really applied
  (it is named "rsms dark" inside the file, the setting says `rsms-dark`). `--click X,Y` / `--hover X,Y` screenshot switches
  open menus so they can be compared with the pictures. Edit, File and View menus checked against the pictures; the rest of
  the menus, the tab bar details (scroll arrows, "+" and list buttons, modified dot, green close x), the gutter's current
  line box and the sidebar are still to compare (next).
* **Step 1 follow-up (2026-11-24):** start-up now looks like your Sublime (one empty "untitled" file, side bar hidden, tab bar with the
  two arrows, green dot for unsaved files, no coloured line on the active square tab); the three demo files moved to
  Help ▸ Welcome Samples. `rebuild_check` compares the first screen with `reference/Capture.PNG`: 62 % before, 86 % now.
  Still different: the gutter's current-line number box, the "+" and list buttons at the right end of the tab bar, the
  window size (1280 x 800 here, 1424 x 829 in the picture), the other menus (Selection, Find, Goto, Tools, Project,
  Preferences, Help) not compared one by one yet.
* **Menus compared with `D:\craft\bojantext menus` (the same 31 pictures as `reference/`), 2026-11-24:** Selection, Goto, Tools, Project, Find, View
  (Indentation, Layout) and Edit match. View ▸ Syntax now has "Open all with current extension as…", sub-menus for packages with several
  syntaxes (ASP, Clojure, Erlang, Git Formats, Go, Haskell …) and no helper syntaxes, as in the picture; `--with-packages` makes a screenshot load the
  Sublime packages. Not matched yet: which packages the original lists flat (C++ and XML are hard-coded from the picture), ActionScript (fails to load),
  the Build System list in screenshots (needs `--with-packages`), Tools ▸ Color Highlighter / Color Highlight menus of your packages, Preferences and Help (no pictures).
* **Open question (2026-11-24):** only one is still open, `unk_ac595143d331d62f`, "exact look of the original window (tab bar height, side bar width, padding)".
  Settled from your pictures: tab bar, menu bar, status bar, menu rows and every bar colour. Not settled: the side bar width and padding and the minimap
  width, because the side bar is hidden in all 32 pictures and the theme files give colours only. They stay estimates (220 px, 110 px) until a picture of your
  Sublime with the side bar shown (View > Side Bar > Show Side Bar) and a file with some text is put in `reference/`.
* **Side bar and minimap measured (2026-11-24, `attachments/picture-1.png`):** side bar 157 px (#22262a, 20 px rows, selected row #393f46, label 29 px from the left,
  close x / green dot at 20 px, heading OPEN FILES bold), minimap 96 px, scroll bar 7 px, tab separators 1 px #797979. Built in; the open question
  `unk_ac595143d331d62f` is resolved. `--show-sidebar` and `--samples` screenshot switches show the side bar with the demo files.
* **Side bar width (2026-11-24):** the side bar can be dragged between 100 and 600 px; the width you drag it to is remembered (setting `sidebar_width`, default 157 px as in your picture).
* **Folder view (2026-11-25, `attachments/picture-2.png`):** the side bar's folder tree now looks like the original's (grey triangles and folder icons, 20 px rows,
  indent 12 px). Fixed on the way: a new file could open scrolled out of view because the saved scroll position was reused for a file with the same internal number
  (ids now start from the clock). Code Folding menu compared with the picture: same items, shortcuts and separators; the items stay greyed until folding is built.
* **Code folding built (2026-11-25, step 4d):** Edit > Code Folding works: Fold (Ctrl+Shift+[), Unfold (Ctrl+Shift+]), Unfold All (Ctrl+K Ctrl+J / Ctrl+0), Fold All = level 1
  (Ctrl+K Ctrl+1) and Fold Level 2-9. A region is a line followed by more deeply indented lines. Folded lines are hidden, a grey "…" marker follows the first line (click to unfold),
  numbers skip the hidden lines, moving the cursor into folded lines unfolds them, and the gutter triangles follow the setting `fold_buttons` (your Sublime has it off, so none are
  drawn for you). Fold Tag Attributes (Ctrl+K, Ctrl+T) hides the attributes of the tag at the caret (2026-11-26). Still not done: folding by syntax (only indentation and tag attributes), keeping folds when lines are added or removed (they are dropped then), saving folds in the session.
  The side bar and text view scroll bars are now 7 px solid like the original's; the window title reads "file • (folder) - Bojan Text".
* **Settings window (2026-11-26):** Preferences ▸ Settings and Preferences ▸ Key Bindings open one window (Appearance, Editor, Colorizer, Markdown, Key bindings). A shortcut change is saved in Bojan Text and wins over the built-in keys and the Sublime keymap; it is not written into Sublime. The new-file button and the file list sit on the right of the tab bar, as in the pictures.
* **Past the old 4-step list (2026-11-26):** extra text encodings, the smaller editor settings (spaces, indent guides, matching brackets, trim on save, reload when the file changes, sidebar side, unsaved-tab dot), Toggle Diff Hunk, tab multi-selection, and word suggestions under the caret after two letters. The four boxes are marked done. Next named step: try a real language server on a saved file.

* **2026-12-04:** tab multi-selection, the 36-encoding lists and folding were already built. Added: folds kept when lines change, column selection with the mouse (middle button, or Shift + right button), drag and drop of selected text (Ctrl copies). Not hand-tested: the two mouse features. Still open: folding by syntax, `.sublime-theme` UI themes, hexadecimal view.

## E. What is left (written 2026-12-07, to continue on Wednesday)
Confirmed working by the person: column selection (middle button / Shift + right button).
1. Try by hand and report: drag and drop of selected text (Ctrl copies), bracket-based folding, hexadecimal view, rsms sidebar and tab colours (switch to an rsms scheme and look).
2. Folding by language syntax (today: indentation and brackets only); keep folds in the saved session.
3. Hexadecimal view is read-only; editing bytes is not built.
4. Sublime's full `.sublime-theme` files are not loaded (only the rsms text colours); Python plugins / Package Control cannot run.
5. Decide what to do with Help ▸ Check for Updates / Indexing Status / Enter License / Report a Bug (hide or explain).
6. Look at the screenshot score: the empty window rates about 68% like reference/Capture.PNG (86% earlier); find which change lowered it.
7. Step through the colour schemes by eye (the contrast table says all 54 pass).

## F. Next session (written 2026-12-09), in this order
1. **Name:** the person is choosing between "Boki Edit" (recommended) and "B-Edit". Check availability (web, GitHub, crates.io), then rename: window title, settings folder, licence text, Help pages. Not renamed yet.
2. **Native languages:** 8 colour schemes (Catppuccin x4, Nord, rsms x3) are now built in (MIT/ISC; notes in assets/schemes/LICENSES.txt). Coding-language syntaxes: the built-in set is native; about 150 more still come from the person's Sublime install. Bundle ones with a clear open licence (do not copy Sublime's own files unless the licence is confirmed). English spell-check is already built in; no other human languages are needed.
3. **MIT licence** is in (LICENSE file, Help page). No payment, licence key or update items exist anywhere; Help keeps those four Sublime items out.
4. Try by hand and report: drag and drop of text (Ctrl copies), bracket folding, hexadecimal view (read-only), rsms sidebar and tab colours.
5. Folding by language syntax and saved folds; editable hexadecimal view.
6. Screenshot score is about 68% against reference/Capture.PNG (was 86%); find which change lowered it.
7. Skipped by decision: Sublime `.sublime-theme` files, Python plugins, Package Control.

## G. Progress saved 2026-12-10, and what is next
Done today: renamed to Boki Edit (program file boki_edit.exe, settings in %APPDATA%\BokiEdit, old settings copied once); MIT licence; 8 open-licensed schemes built in; 209 coding-language syntax files and the Sublime colour schemes bundled inside the program (assets/languages.zip, unpacked on first start); Sublime no longer read at run time (one-time copy of the person's own preferences and key map into BokiEdit\Packages\User); Sublime mentioned only in the Thanks note on the Licenses page.
Next:
1. Test by hand without Sublime in the way: open files in several languages (Python, Rust, HTML, Go, SQL...), switch colour schemes, check the Language Packages window.
2. Test by hand: column selection (confirmed ok), drag and drop of text, bracket folding, hexadecimal view, rsms sidebar/tab colours.
3. ActionScript syntax failed to load before (too many scopes); check it.
4. Leftover Sublime words in code comments and the .sublime-* file format names are fine; the "Bojan Night / Bojan Day" scheme names could be renamed to Boki.
5. Folding by language syntax and saved folds; editable hexadecimal view.
6. Screenshot score is about 68% against reference/Capture.PNG (was 86%): find which change lowered it.
7. Keep private: the bundled language files keep their own licences, do not publish this build with them.
