# Edit CoCo: notes for Claude

A text and BASIC editor for the TRS-80 Color Computer 3 (32, 40 and 80
column modes), built from Edit CBM (`~/Coding/edit-cbm`, copied 2026-12-02,
history dropped), which was built from Edit Atari. Repository: github.com/Calab/edit-coco (Steve creates it).
GPL-3.0-or-later.

**Start by reading `private/notes/PLAN.md`** (every decision so far), then
`private/Outline.txt` (Steve's original outline; `private/` is git-ignored)
and `private/notes/HANDOFF.md`. Edit CBM's CLAUDE.md (`~/Coding/edit-cbm`)
has the Working rules below, which are the same ones.

## Status (2026-12-03)
Version 0.1.1 (0.1.0 released 2026-12-03 from the GitHub coco-disk tag; 0.1.1 uses
coco-disk from crates.io), pushed. Builds, runs, and passes
fmt / clippy / tests. Done so far (git log has each step):
- Copied from Edit CBM, renamed (`crates/coco`, `apps/edit-coco`); the old
  Commodore code is in `~/Coding/edit-cbm` for reference.
- Text boxes: Ctrl+Z / Ctrl+Y undo and mouse drag-select
  (`private/notes/PORTING-NOTES.md` and `PORTING-NOTES-2.md` list the
  changes for edit-cbm / edit-atari).
- `Machine` glyphs are 12 rows (`Glyph`, `glyph_height()`: 12 for the
  32-column VDG cells, 8 for 40/80); atlas, grid, print and fonts page
  follow. New `Machine` hooks: `cell_colors` (graphics blocks carry their
  colour), `cursor_style` (Block / Cycle / Underline), `options` +
  `cycle_option` (View menu items; saved per system as `options = a,b`),
  `screen_look` (the machine decides text/background/border colours).
- Three systems: `coco32` (start-up: lower case set, green, zoom 2, no
  line numbers, fixed 32 columns), `coco40`, `coco80`. Fixed/full width is
  the existing View > N Columns (F4) toggle.
- 32 columns: HotCoCoWithT.ttf (set 0, lower case) and HotCoCo.ttf (set 1,
  inverse; F7), drawn 8x12 straight from the TTFs. Dark text on green or
  orange paper, View > Screen / Colors (invert). Graphics blocks $80-$FF:
  right Ctrl+0 cycles the colour (status bar `GFX GRN`), right Ctrl+Q W E R
  T Y A S D F G Z X C V B types the 16 patterns (Q = empty). Cursor cycles
  7 colours at ~8.7 Hz (115 ms).
- 40/80: same font cropped to 8 rows (`font::crop8`, a stand-in for the
  real CoCo 3 font), white on black, blinking underline cursor, no
  attributes yet.
- Control-code menu items (Show/Highlight/Act on Codes) removed from View;
  `show_codes` defaults off.
- Keyboard: machine CTRL is right Ctrl (left Ctrl keeps the editor's
  shortcuts, which collide with Q-B), as in Edit CBM.

- BASIC (Color, Extended, Disk): tokenized `.BAS` read and written,
  checked byte for byte against the ROMs in XRoar (fixtures in
  `crates/coco/tests/fixtures`). `.BIN` and data files open as text.
- Image Manager over coco-disk (`apps/edit-coco/src/disk.rs`, git
  dependency on coco-disk 0.2.1 from crates.io; `Volume::volumes` counts the sides, `open_volume` opens one); two-sided images ask for a side
  (`Dialog::choose_side`, `App::image_side`).
- 40/80 attributes: `Document` keeps a parallel attribute byte per
  character (bg bits 0-2, fg 3-5, underline 6, flash 7; 0 = the screen's
  own colours) and `typing_attr`. Right Alt + 1-8 (fg), +Shift (bg), U, F,
  0 (`AttrChange`); status bar shows it. `.SCR` files (`crates/coco/src/
  screen.rs`): `SCR`, width, (char, attr) pairs, `$0D` ends a line. Text
  opened as .TXT saves back as .TXT; with attributes, Save asks .SCR or
  text (`Purpose::KeepAttributes`). BASIC and 32 columns have none.
- Hex view: on narrow screens Tab switches offsets / characters.
- PDF: cell backgrounds (`Cell::bg`) for attributes and graphics blocks.

- Icons (`assets/icons`, from the 32-column `A`; command in the README),
  introductions `samples/Intro-32.txt`, `Intro-40.scr`, `Intro-80.scr`
  (made by `tools/make-intros.py`). Save As .SCR from text gives every
  character the screen's default attribute; opening a .SCR turns that
  default back into "no attribute".
- Commodore/Atari leftovers removed from retro-sdl/retro-core wording; the
  right Alt is the attribute key (`right_alt = attr|altgr`, Alt+Shift
  only keeps Windows from taking it for the language hotkey).

- Copy/Cut/Paste inside the editor keep attributes (`App::clip_attrs`, used
  only while the clipboard text is unchanged). Free cursor (View > Free
  Cursor, `free_cursor`, default off, also in Preferences, any width mode): the cursor goes into
  empty space past a line's end or below the last line (`Editor::free`,
  `click_screen`); spaces/blank lines are added only when typing, Enter,
  Tab or paste (`Editor::realize`). Tests: `crates/coco/tests/free_cursor.rs`.

- Save As suggests `Untitled.TXT` (or .SCR with attributes). The first attribute in a text
  document asks "change to SCR?" (`Purpose::AttributesInText`, `pending_attr`); the
  status bar shows the format and its extension.

- F keys (same plan in all three Edit projects): F1 help, F2 save, F3 find /
  Shift+F3 previous, F4 fixed width / Shift+F4 line numbers, F5 free cursor,
  F6 machine option 1 / Shift+F6 option 2 (32: orange/green, normal/inverse;
  40/80: text colour, background colour), F7 charset, F8 hex, F9 prefs,
  F10 menu. Handled in `App::key_down` (`fkey`), labelled in `menu.rs`,
  listed in the help (`view.rs`), `main.rs` and the README. On a Mac the
  same are left Option+Command+letter (F1 K, F4 C, Shift+F4 L, F5 R, F6 O,
  Shift+F6 B, F7 I, F8 X): `key_down` (editor_ctrl block) and
  `menu::shortcut_text`, which the menus and help show.

## To do
1. coco-disk 0.2.1 is on crates.io. README screenshots (Steve).
2. `retro_core::attrs` (colour/reverse control codes) is unused by the
   CoCo; could go. Tests in config.rs and tabs.rs still use c64/atari names.
3. An Export menu item for "text without attributes" (Save as text covers
   it). Steve is looking for a word-processor attribute standard.
4. XRoar check of other BASIC corners, `.BIN` handling.

## Working with Steve
- Steve Norton: expert in 8-bit machines, new to Rust; explain cargo steps
  plainly. VS Code on Ubuntu.
- **Agree a plan before building anything new** (write it in `tmp/`).
- Commit only when asked; end commits with the Co-Authored-By line from
  the session. Push only after asking. `gh` may not be installed.
- Files for Steve to review go in `tmp/` (git-ignored; it can be emptied
  at any time, so nothing to keep goes there). Files to keep go in
  `private/` (`private/notes/` for plans and hand-offs): git-ignored,
  never commit it.
- Dashes, not underscores, in internal names (`retro-core`, `edit-coco`).
- Mimic the real machine; follow Edit CBM/Atari's approach unless there is
  a reason not to, and note shortcomings for the sibling projects.
- CI: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace`.

## Related projects
- **coco-disk** (`~/Coding/coco-disk`): Steve's disk-image crate (RS-DOS,
  OS-9, DragonDOS). API in `src/volume.rs` (`Volume::open_side` for
  two-sided images). Edit CBM / Edit Atari keep their own retro-core and
  retro-sdl copies; don't change them from here.
