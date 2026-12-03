# Edit CoCo: notes for Claude

A text and BASIC editor for the TRS-80 Color Computer 3 (32, 40 and 80
column modes), built from Edit CoCo (`~/Coding/edit-coco`, copied 2026-12-02,
history dropped). Repository: github.com/Calab/edit-coco (Steve creates it).
GPL-3.0-or-later.

**Start by reading `tmp/PLAN.md`** (every decision so far), then
`private/Outline.txt` (Steve's original outline; `private/` is git-ignored).
`tmp/from-cbm/` holds the Edit CoCo notes and its CLAUDE.md; the Working
rules below are the same ones.

## Status (2026-12-02)
Version 0.1.0, nothing pushed (no remote yet). Builds, runs, and passes
fmt / clippy / tests. Done so far (git log has each step):
- Copied from Edit CBM, renamed (`crates/coco`, `apps/edit-coco`); the old
  Commodore code is in `tmp/from-cbm/src` for reference (git-ignored).
- Text boxes: Ctrl+Z / Ctrl+Y undo and mouse drag-select
  (`tmp/PORTING-NOTES.md` lists the changes for edit-cbm / edit-atari).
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

## To do (order in `tmp/PLAN.md`)
1. BASIC: Color BASIC, Extended BASIC and Disk BASIC tokenized `.BAS`
   files (tokens, CRUNCH-like encoding), binaries (`.BIN`) and data files
   as Edit CBM does. Verify against XRoar (`/usr/bin/xroar`).
2. 40/80 attributes (see the open question in the hand-off notes).
3. coco-disk Image Manager (`retro_core::disk::DiskImages`), side prompt
   for two-sided images (`Volume::open_side`). Path dependency for now.
4. Hex view toggle (offset column / character column in 32 columns).
5. PDF: colour or monochrome, background optional (check `print_page`).
6. README, icons, packaging, CI, THIRD_PARTY.txt (still the CBM one),
   Help text/intro for 40/80, remove leftover Commodore wording in
   retro-sdl ("C=", "Commodore key" preferences, Atari/CBM comments).

## Working with Steve
- Steve Norton: expert in 8-bit machines, new to Rust; explain cargo steps
  plainly. VS Code on Ubuntu.
- **Agree a plan before building anything new** (write it in `tmp/`).
- Commit only when asked; end commits with the Co-Authored-By line from
  the session. Push only after asking. `gh` may not be installed.
- Files for Steve to review go in `tmp/` (git-ignored). `private/` is
  git-ignored: never commit it.
- Dashes, not underscores, in internal names (`retro-core`, `edit-coco`).
- Mimic the real machine; follow Edit CoCo/Atari's approach unless there is
  a reason not to, and note shortcomings for the sibling projects.
- CI: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace`.

## Related projects
- **coco-disk** (`~/Coding/coco-disk`): Steve's disk-image crate (RS-DOS,
  OS-9, DragonDOS). API in `src/volume.rs` (`Volume::open_side` for
  two-sided images). Edit CoCo / Edit Atari keep their own retro-core and
  retro-sdl copies; don't change them from here.
