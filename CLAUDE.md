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
Just copied. The code is still Edit CoCo (crates/cbm, apps/edit-coco) and has
not been renamed or built here yet. See the build order in `tmp/PLAN.md`.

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
