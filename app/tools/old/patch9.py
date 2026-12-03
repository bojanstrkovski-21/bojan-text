# One-off patch: Help page answer about Sublime plugins / packages / language servers.
import io
p = 'src/app/menus.rs'
s = io.open(p, encoding='utf-8').read()
old = r"## Settings\nPreferences ▸ Settings opens the settings file"
assert old in s
new = (
    r"## Can Sublime plugins and packages be used here?\n"
    r"What was tested on this PC (Tools ▸ Sublime Packages shows the live numbers):\n\n"
    r"| Part of a Sublime package | Works here? |\n|---|---|\n"
    r"| Languages (`.sublime-syntax`, including ones that extend another) | **Yes.** 208 of 209 load; only ActionScript fails (too many scopes). |\n"
    r"| Color schemes (`.sublime-color-scheme`, `.tmTheme`) | **Yes.** All 43 found are in Preferences ▸ Select Color Scheme. |\n"
    r"| Snippets (`.sublime-snippet`) | **Yes.** Tools ▸ Snippets, and Tab after a trigger word. |\n"
    r"| Build systems (`.sublime-build`) | **Yes.** Tools ▸ Build System / Build (Ctrl+B). |\n"
    r"| Macros (`.sublime-macro`) | **Listed**, the common Default ones run; the rest need Sublime's macro engine. |\n"
    r"| LSP settings (`LSP.sublime-settings`) | **Yes.** The servers you set up for Sublime's LSP package are started by the built-in language-server client. |\n"
    r"| Python plugins (`.py`, 361 files found: Package Control, MarkdownPreview, Color Highlighter, …) | **No.** They run inside Sublime Text's own plugin host and call its private `sublime` / `sublime_plugin` interface; that host only talks to `sublime_text.exe`, so it can't be borrowed. |\n"
    r"| Package Control (installing packages) | **No**, for the same reason. Copy a `.sublime-package` file into your Sublime Packages folder, then Tools ▸ Sublime Packages ▸ Rescan. |\n\n"
    r"Things your Python packages did are built in instead: Color Highlighter / ColorHints → the colorizer (more formats, picker on Alt+Click); MarkdownPreview → the live preview (Alt+M) and browser preview (Alt+B).\n\n"
    r"Language servers: the original has no language-server code of its own (it is the Python LSP package). Bojan Text has its own client: hover, errors, go to definition, find references. It needs the server program (rust-analyzer, pyright, typescript-language-server, clangd…) installed; none were found on this PC.\n\n"
    r"## Settings\nPreferences ▸ Settings opens the settings file"
)
s = s.replace(old, new, 1)
io.open(p, 'w', encoding='utf-8', newline='\n').write(s)
print('patched9')
