# Edit CoCo: notes for Claude

A text and BASIC editor for the TRS-80 Color Computer 3 (32, 40 and 80
column modes), for Linux, Windows and macOS. Written in Rust with SDL2
(bundled, statically linked) and a self-drawn character grid.
GPL-3.0-or-later. Repository: github.com/Calab/edit-coco. Built from Edit
CBM (`~/Coding/edit-cbm`, copied 2026-12-02, history dropped), which was
built from Edit Atari (`~/Coding/edit_atari`); all three are maintained
separately. The README describes the features for users; older plans and
hand-off notes are in `private/notes/`.

## Status (2026-12-06)
Version 0.3.2 (released 2026-12-07; 0.3.1 and 0.3.0 on 2026-12-06, 0.2.1 and 0.2.0 on 2026-12-05, 0.1.1 and 0.1.0 were released on
2026-12-03; 0.1.1 uses coco-disk from crates.io). Builds, runs, and passes
fmt / clippy / tests; `git log` has each step. 0.3.0: Save As asks the type
first, attributes in BASIC ask to change to SCR, the CoCo 3's high bytes and
control characters on 40/80 columns, hex view colours. 0.2.0 added the free
cursor, the standard F keys and Mac chords, attributes kept on copy and
paste, the "change to SCR?" prompt, Save As extensions, the status bar's
format and extension, and hex view changes. Steve has tested the
Linux, Windows and Mac Intel builds; untested by hand: the Apple silicon
`.dmg` (Steve has no such Mac) and the Mac chords. To do:
1. `retro_core::attrs` (colour/reverse control codes) is a leftover of the
   Commodore code, mostly unused by the CoCo. Tests in `config.rs` and
   `tabs.rs` still use c64/atari names.
2. An Export menu item for "text without attributes" (Save as text covers
   it). Steve is looking for a word-processor attribute standard.
3. XRoar check of other BASIC corners, `.BIN` handling.

## Layout
- `apps/edit-coco`: `main.rs` (the `AppSpec`: name, help text, file types,
  introductions), `disk.rs` (CoCo disk images, the only code that uses
  coco-disk).
- `crates/retro-core`: machine-neutral editor: `Document`, `Editor`,
  `Layout`, `Machine` / `FileFormat` traits, search, tabs, clipboard, PDF
  printing.
- `crates/coco`: everything CoCo: `machine.rs` and `model.rs` (the three
  systems), `palette.rs`, `font.rs` (HotCoCo TTFs, `crop8`), `keyboard.rs`,
  `basic.rs` (Color, Extended, Disk BASIC), `text.rs` (CoCo text),
  `screen.rs` (.SCR); tests in `tests/` (BASIC fixtures from XRoar, free
  cursor).
- `crates/retro-sdl`: the window, menus, dialogs and pages (`app.rs`,
  `view.rs`, `menu.rs`, `prefs.rs`, `config.rs`, `hexview.rs`,
  `image_page.rs`, `new_image.rs`, `source.rs`, `local_time.rs` ...).
- `tools/` (`fontgen`, `make-intros.py`, `third_party.sh`), `assets/` (fonts,
  icons, screenshots), `samples/`, `packaging/` (linux `.deb`, `.rpm` and
  `install.sh`, windows Inno Setup, macos `Info.plist`),
  `.github/workflows/build.yml`.
- Keep machine-specific code behind the `Machine` / `FileFormat` traits.
  Internal names use dashes (`retro-core`, `retro-sdl`, `edit-coco`); Rust
  code writes `retro_core`, as Cargo maps it. Display name: "Edit CoCo".
  The GitHub repository and the project folder are `edit-coco`; Edit
  Atari's are `edit_atari`.

## Design decisions (Steve's)
- **Keep SDL.** Menu bar, dialogs and status bar look like a normal desktop
  app and are drawn in the system UI font (`UiFont`, `menu::THEME`); the
  CoCo font is only for document text.
- **Systems:** `coco32` (start-up: lower case set, green, zoom 2, no line
  numbers, fixed 32 columns), `coco40`, `coco80`; each can be fixed width
  (View > N Columns) or the window's width. Settings are kept per system.
- **32 columns:** 8x12 glyphs straight from HotCoCoWithT.ttf (set 0, lower
  case) and HotCoCo.ttf (set 1, inverse; F7) in `assets/fonts/hotcoco`
  (the 2Y variants are not used). The HotCoCo fonts are under Kreative
  Software's free-use licence (`FreeLicense.txt`: not GPL; the font files
  may not be modified, so packages ship them unchanged with the licence;
  cropping glyph rows at run time for 40/80 columns doesn't touch the
  files). Dark text on green or orange paper
  (View > Screen / Colors invert). The cursor is a full cell cycling the
  seven colours that aren't the paper at ~8.7 Hz (115 ms), the character
  under it readable.
- **Graphics blocks $80-$FF (32 columns):** colours in order green,
  yellow, blue, red, white, cyan, magenta, orange; code = 128 + 16 *
  colour + bits (low to high: bottom right, bottom left, top right, top
  left). Right Ctrl+0 cycles the colour (status bar `GFX GRN`); right Ctrl
  + `Q W E R T Y / A S D F G / Z X C V B` types the 16 patterns (Q empty).
- **Bytes $80-$FF on 40/80 columns** are text, as on a real CoCo 3 (Steve
  checked the hardware): $80-$9F the accented characters in
  `font::ACCENTED` (Ç ü é â ä à å ç ê ë è ï î ß Ä Å Ó æ Æ ô ö ø û ù Ø Ö Ü § £
  ± ° ƒ), drawn by `font::crop8_accented` (accents touch their letters),
  $A0-$FF the ASCII character for the byte less 128. Graphics blocks are 32
  columns only (`cell_colors`), so a block pasted into 40/80 shows as its
  character. ASCII 94-96 show ↑ ← ^ on 40/80 (`font::ascii_slot`); 32
  columns the same, and in the inverse set 96 is an inverse @, 123-125 inverse [ \ ] and 126
  an inverse up arrow (Steve checked the hardware). The `|` has a break in the
  middle (`font::break_pipe`). Bytes 127
  and 255 draw a bar along the bottom (`font::BAR8`); 127 on 32 columns is an
  underscore (lower case set) or an inverse left arrow (inverse set). PC `^`
  `_` and backtick type 94 95 96; right Ctrl+- types 127 and right Ctrl+6 96
  (`CocoKeyboard::handle`).
- **Accented characters** (`crates/coco/src/chars.rs`): bytes $80-$9F are
  real Unicode letters on the clipboard and in Unicode / Standard exports,
  the same on every screen (so copied from 40 columns they paste into 32 as
  blocks). Every conversion must round-trip, so $A0-$FF and 127/255 stay in
  the Private Use Area (never the ASCII look-alike). Typing, paste and Import
  accept the CoCo's 32 letters, else the nearest ASCII (ñ -> n, curly
  quotes); no match is skipped (typing, paste) or `?` (Import). No chords.
- **Keyboard:** machine CTRL is the right Ctrl (either Ctrl on a Mac;
  Preferences can leave the left one to macOS); the left Ctrl keeps the
  editor shortcuts (Cmd on a Mac). The left Alt is the system's (Alt+letter
  opens menus). `RETRO_EDITOR_LOGKEYS=1` prints key events.
- **40/80 columns:** the same font cropped to 8 rows (`font::crop8`, a
  stand-in for the real CoCo 3 font), black text on a background chosen
  from the 8 colours (green by default), blinking underline cursor.
- **Attributes (40/80 only):** `Document` keeps a parallel attribute byte
  per character (background bits 0-2, foreground 3-5, underline 6, flash 7;
  0 = the screen's own colours) and `typing_attr`, which stays until
  changed. Right Alt + 1-8 (foreground), + Shift (background), U, F, 0
  (`AttrChange`); the status bar shows it. BASIC and 32 columns have none.
  The right Alt is the attribute key (`right_alt = attr|altgr`; Alt+Shift
  only keeps Windows from taking it for the language hotkey).
- **Menus:** File, Edit (with Preferences), View (zoom, N Columns, line
  numbers, free cursor, Fonts, second charset, the machine's options, Hex
  View), System, Help (Keyboard Help, Introduction, Copy Samples, GitHub
  Releases, About). No Options menu. Help > Introduction opens the current
  system's introduction as an untitled document named INTRODUCTION; Help >
  Copy Samples copies `samples/` into an "Edit CoCo Samples" folder inside
  a folder the user picks, asking before replacing files that differ; Help
  > GitHub Releases opens `<repository>/releases` (`AppSpec.repository`,
  from `Cargo.toml`).
- **Open never alters a file.** File > Import does whatever conversion is
  needed (PC text to CoCo text); File > Export writes text for other
  systems. Paste is as is.
- **Removed from the Commodore code:** key click, the control-code items
  (Show/Highlight/Act on Codes; `show_codes` defaults off), the cursor blink
  preference.
- **Free cursor** (View > Free Cursor, F5, Preferences; `free_cursor`, off
  by default, any width mode; not in hex view or text boxes): the cursor
  goes into empty space past a line's end or below the last line
  (`Editor::free`, `free_step`, `click_screen`); spaces and blank lines are
  added only when typing, Space, Enter, Tab or paste, as one undo step
  (`Editor::realize`). Right at the screen edge goes to the next line
  (stops at the last line's edge); Left at the left edge goes to the right
  edge of the line above. A click that stays in its cell is a click
  (`App::drag_cell`). Tests: `crates/coco/tests/free_cursor.rs`.
- **Clipboard:** Copy/Cut/Paste inside the editor keep attributes
  (`App::clip_attrs`, used only while the clipboard text is unchanged).
- **Status bar** shows the file's format and its default extension (`TEXT
  .TXT`, `SCREEN .SCR`); the title bar shows the file's real name.
- **No Snap, no Flatpak / Flathub:** releases are on GitHub only (archives
  plus installers). Don't propose store packaging.

## Function keys and Mac chords (the same plan in all three Edit projects)
F1 help, F2 save, F3 / Shift+F3 find next / previous, F4 fixed width /
window width, Shift+F4 line numbers, F5 free cursor, F6 machine option 1 /
Shift+F6 option 2 (32 columns: orange or green screen / normal or inverse
colours; 40 and 80: text colour / background colour), F7 charset, F8 hex
view, F9 Preferences, F10 menus. On a Mac the F keys need Fn, so each also
has left Option+Command+letter: K help, C columns, L line numbers, R free
cursor, O option 1, B option 2, I charset, X hex view; ⌘S, ⌘G / ⇧⌘G and ⌘,
are the usual ones. Use the LEFT Option: the right one is the attribute
key. The letters differ between the projects because the machines differ. Code: `App::key_down` (`fkey`, and the `editor_ctrl`
block for the chords), `menu::shortcut_text` (what menus and help show on a
Mac), the help text in `view.rs`, `main.rs` and the README. Keep these in
step when adding a key. Only plain F keys act: Shift or Alt with an F key
does nothing except Shift+F3 / F4 / F6.

## Files
- `.TXT`/`.DAT`: CoCo text (CR line ends). New documents are `UNTITLED.TXT`
  (or `.SCR` once they have attributes).
- `.BAS`: tokenized Color, Extended and Disk BASIC, read and written,
  checked byte for byte against the ROMs in XRoar (fixtures in
  `crates/coco/tests/fixtures`; Reopen As picks the BASIC). `.BIN` and
  other data files open as text.
- `.SCR` (`crates/coco/src/screen.rs`): `SCR`, width, (char, attr) pairs, a
  lone `$0D` ends a line; opening one switches to its width. Text opened as
  .TXT saves back as .TXT. The first attribute typed in a text document
  asks "change to SCR?" (`Purpose::AttributesInText`, `pending_attr`; Keep
  as text drops the attribute), and Save with attributes asks .SCR or text
  (`Purpose::KeepAttributes`). Save As .SCR gives every character the
  screen's default attribute; opening a .SCR turns that back into "no
  attribute". Save As suggests the format's extension.
- Hex view (F8): the bytes Save would write; on narrow screens Tab switches
  offsets / characters; on 40/80 a byte of $80+ shows reversed as the byte
  less 128; graphics blocks keep their colours.
- PDF: cell backgrounds (`Cell::bg`) for attributes and graphics blocks.
- Icons (`assets/icons`, from the 32-column `A`; command in the README);
  introductions `samples/Intro-32.txt`, `Intro-40.scr`, `Intro-80.scr`
  (made by `tools/make-intros.py`).

## Disk images (the coco-disk crate)
`coco-disk` (`~/Coding/coco-disk`, on crates.io) is Steve's own crate for
RS-DOS, OS-9 and DragonDOS images. Read `~/Coding/coco-disk/src/volume.rs`
first; its own `CLAUDE.md` holds the decisions behind it. Change the crate
there, not here. The CoCo side is `apps/edit-coco/src/disk.rs`; the pages
are in `crates/retro-sdl` (`image_page.rs`, `new_image.rs`, `source.rs`). The
Open and Save to Image pages have Rename... (F2 there, not Save) and
Delete... (Delete key). A two-sided image (`Volume::volumes` counts the
sides, `open_volume` opens one) asks for a side (`Dialog::choose_side`,
`App::image_side`) and keeps it until another image is opened. To use a newer release change the version in
`apps/edit-coco/Cargo.toml`, then `cargo update -p coco-disk`.

## Samples
`samples/` holds only our own, public files, shipped in every package (the
.deb puts them in `/usr/share/edit-coco/samples` and the fonts in
`/usr/share/edit-coco/assets/fonts/hotcoco`; `find_dir` in `main.rs` looks
there). Other people's and copyrighted files go in `private/samples/`
(git-ignored, never on GitHub). Steve's CoCo and Dragon collection is
mounted at `/mnt/NAS_Storage/Retro Computing & Emulation/TRS-80 Coco;
Dragon/`; disk and cartridge images are in its `! Software` folder (`Carts`,
`Disk`, `Tape`, `SDPAKs`, `OS9 Ease of Use`, `TextMaster`). Searching the
whole NAS is slow; copy files used for testing into `private/samples/`. Test BASIC
against XRoar (`/usr/bin/xroar` runs the real ROMs; see
`~/Coding/coco-disk/CLAUDE.md` and its `tests/xroar.rs`). Screenshots:
`RETRO_EDITOR_SNAPSHOT=path.bmp` (convert with ImageMagick `convert`),
`RETRO_EDITOR_SYSTEM=n`, `RETRO_EDITOR_MENU=n`; keep test settings out of
`~/.config` by pointing `XDG_CONFIG_HOME` at a scratch folder.

## Releasing
Write the release's description in `packaging/release-notes/vX.Y.Z.md` (what
changed, for users; end with the Full Changelog link). The workflow uses it as
the release body; with no file it falls back to generated notes. Bump the
workspace `version` in `Cargo.toml`, the README Installing table
and the example in the `packaging/windows/edit-coco.iss` header, commit,
then tag `git tag -a vX.Y.Z`. Pushing a `v*` tag makes `.github/workflows/build.yml` build and
publish nine packages (`.deb`, `.rpm`, Inno Setup `.exe`, two `.dmg`, and archives);
`main` is pushed first and then the tag, so two Actions runs is expected.
Push only after asking Steve. `gh` is installed and logged in as Calab (`gh
run list`, `gh run watch`, `gh release view`). The Inno Setup `AppId` GUID
in `packaging/windows/edit-coco.iss` must never change. There is no Apple
Developer account, so the README explains the Gatekeeper workaround.

## Working with Steve
- Steve Norton, the author: expert in 8-bit machines, new to Rust; explain
  cargo steps plainly. VS Code on Ubuntu. About box: "Author: Steve Norton
  and Claude AI", "Copyright © 2026 Steve Norton".
- **Agree a plan before building anything new:** write it down, ask, wait.
  Plans and hand-off notes to keep go in `private/notes/`.
- Commit only when asked; end commit messages with the Co-Authored-By line
  the session gives. **Push only after asking Steve first.**
- Files for Steve to review go in this project's `tmp/`, not the session
  scratchpad. `tmp/` is git-ignored and can be emptied at any time, so
  nothing to keep goes there; files to keep go in `private/` (git-ignored,
  never commit it).
- Mimic the real CoCo behaviour; check against XRoar.
- CI must pass `cargo fmt --check`, `cargo clippy --workspace --all-targets
  -- -D warnings` and `cargo test --workspace`.

## Related projects
- **coco-disk** (`~/Coding/coco-disk`): the disk-image crate, above.
- **Edit CBM** (`~/Coding/edit-cbm`) and **Edit Atari** (`~/Coding/edit_atari`)
  keep their own copies of `retro-core` / `retro-sdl`, maintained
  separately by Steve's choice. Port changes by hand. Change either project
  only when Steve asks; if work here means they should be updated too,
  suggest it, and note shortcomings found here for them.
