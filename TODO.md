# TODO: from prototype to drop-in replacement

The goal: someone who has used uEmacs/PK since the 1980s sits down, types,
and nothing surprises them. Every keystroke does what `ebind.h` says it
does. Modern additions only go on keys the original leaves unbound, and
never change what a bound key does.

## Done in the prototype

- [x] Key table transcribed from `ebind.h`, oddities included (`^Z` page up, `M-Z` quick exit, `^S` plain search, Remove kills region)
- [x] `ESC` as Meta (and `^]` doing nothing, as in the original), `^X` prefix, `^U`/`ESC <digits>` numeric arguments, `^Q` quoting
- [x] Motion: characters, lines (with goal column), words (uemacs `M-F` semantics), pages (two thirds), paragraphs, `M-G`, `M-^F`
- [x] Kill buffer with uemacs append rules (`^K`, `^W`, `M-W`, `M-D`, `M-DEL`, `^Y`)
- [x] Case: `M-U` `M-L` `M-C` `^X^U` `^X^L`; `^T`, `^O`, `^C`, `^J`, `^X^O`, `^X^T`
- [x] Search `^S` `^R` terminated by ESC, `M-R` replace, `M-^R` query replace
- [x] Files: `^X^F` `^X^R` `^X^I` `^X^S` `^X^D` `^X^W` `^X N`; buffers `^X B` `^X X` `^X K` `M-^N`
- [x] `^X^C` with the "Modified buffers exist" question, `M-Z` quick exit
- [x] `^X =`, `^X ?`, `M-X`, `M-^C`, `M-~`
- [x] Mode line in the uemacs format, `$` on long lines, recentring
- [x] Window with libadwaita decorations on GNOME (via sctk-adwaita)
- [x] Follows GNOME light/dark, accent colour and fonts, Adwaita and Yaru, live
- [x] Buffer tabs, main menu showing the uemacs keys, status bar, prompt bar
- [x] Mouse: click moves dot, drag sets the region, wheel scrolls
- [x] Open / Save As through the XDG portal file chooser
- [x] Keyboard Shortcuts window (F1), built from the live key table
- [x] File locking, compatible with the C original (both use `flock()`)
- [x] Key table checked against `ebind.h`/`names.c`

## Windows

- [ ] `^X 2` split, `^X 1` delete others
- [ ] `^X O` / `^X P` with a dot per window
- [ ] `^X 0` delete window
- [ ] `^X Z`, `^X ^`, `^X ^Z`, `^X W` resize
- [ ] `^X ^N` / `^X ^P` scroll window
- [ ] `M-^V` / `M-^Z` scroll the other window
- [ ] `^X ^B` list buffers

## Editing

- [ ] Incremental search `^X S` / `^X R` (and the VT220 Find key)
- [ ] Keyboard macros `^X (` `^X )` `^X E`
- [ ] `M-Q` fill paragraph, `M-J` justify paragraph, `M-^W` kill paragraph
- [ ] Modes: `^X M`, `^X ^M`, `M-M`, `M-^M`, shown in the mode line
  - [ ] Wrap (with the `wrap-word` hook)
  - [ ] Exact (case-sensitive search)
  - [ ] Over (overwrite)
  - [ ] View (read-only), and `^X ^V` view-file
  - [ ] Magic (regex search)
  - [ ] Cmode (C indentation)
- [ ] `^X ^A` detab, `^X ^E` entab
- [x] `^X F` without an argument sets the fill column to 1, as uemacs does
- [ ] Check paragraph motion against `is_new_para()` exactly
- [ ] Check `M-D` against `cmd_delete_next_word()` on edge cases (end of buffer)
- [ ] uemacs has no undo. If we add one, it goes on an unbound key and is off by default

## Configuration

- [ ] Startup file: `~/.emacsrc` / `.emacsrc` in the uemacs command language
- [ ] `M-K` bind-to-key, `M-^K` unbind-key
- [ ] `^X A` set, `$variables` (`$fillcol`, `$tab`, `$scroll`, `$jump`…)
- [ ] `M-^E` execute procedure, `^X $` execute program
- [ ] `M-A` apropos, `M-?` help
- [ ] Font and colour overrides in a config file (the desktop's are the default)

## Files and system

- [ ] TAB (and space) completes file names in file prompts
- [ ] Preserve CRLF line endings
- [ ] Warn when the file changed on disk
- [x] File locking like `lock.c`: `flock()` per file, "File in use, override (y/n)?", works both ways with the C original
- [ ] Read command-line files lazily, when first shown, as uemacs does (today several locked files at startup ask over each other)
- [ ] `^X !` shell command, `^X #` filter buffer, `^X @` pipe command, `^X C` shell
- [ ] `^X D` suspend: in a GUI, minimise the window
- [ ] Non-UTF-8 files (Latin-1) round-trip unchanged
- [ ] Big files: replace `Vec<Vec<char>>` with a rope

## Display

- [ ] Wide (CJK) characters take two cells
- [ ] Per-line horizontal scroll exactly like `display.c`
- [ ] Close buttons on tabs (with the `^X K` rules)
- [ ] High-contrast mode and the GNOME text-scaling factor
- [x] Tested in a nested GNOME 50 session: sctk-adwaita title bar, light, dark, accent switching live
- [ ] Check on real Fedora Workstation and Ubuntu Desktop: Xorg sessions, every accent, Yaru
- [ ] Check with the Adwaita fonts installed (only the fallback, DejaVu Sans Mono, was tested)
- [ ] Shorten long paths in the status bar (`~` for home, ellipsis in the middle)
- [ ] Primary-selection / clipboard integration that does not steal `^C`/`^X`/`^V`
- [ ] Blinking cursor, optional

## Frontends

- [ ] Terminal frontend (crossterm), so `em` works over ssh like it always did
- [ ] `.desktop` file and icon
- [ ] Flatpak / distro packaging
- [ ] Force sctk-adwaita decorations on non-GNOME Wayland (KDE uses its own)
