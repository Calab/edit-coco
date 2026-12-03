//! Drawing the character grid with a glyph-atlas texture.

use retro_core::Machine;
use sdl2::pixels::{Color, PixelFormatEnum};
use sdl2::rect::Rect;
use sdl2::render::{BlendMode, Canvas, Texture, TextureCreator};
use sdl2::video::{Window, WindowContext};

/// Colours for one machine's look.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub background: (u8, u8, u8),
    pub foreground: (u8, u8, u8),
    pub border: (u8, u8, u8),
    /// Text past the line-length warning column.
    pub warning: (u8, u8, u8),
    /// Selected text: background and character colours. Distinct from
    /// inverse video so selections can't be mistaken for inverse text.
    pub selection: (u8, u8, u8),
    pub selection_text: (u8, u8, u8),
    /// Control codes when Highlight Codes is on: a colour the machine
    /// doesn't have, so they stand out.
    pub codes: (u8, u8, u8),
}

/// A machine's selectable colours as a grid of hues x luminances (the
/// A SETCOLOR-like model; a machine with a plain list of colours can use
/// one luminance).
#[derive(Clone, Copy)]
pub struct ColorModel {
    pub hues: u8,
    /// How many of the hues text and the border can use (some machines'
    /// characters and border have 8 of its 16 colours).
    pub text_hues: u8,
    pub border_hues: u8,
    pub lums: u8,
    /// How luminance is numbered for display (: 0, 2 ... 14).
    pub lum_step: u8,
    pub rgb: fn(u8, u8) -> (u8, u8, u8),
    /// The colour's name in the machine's terms, e.g. "$94".
    pub label: fn(u8, u8) -> String,
    pub default_text: (u8, u8),
    pub default_background: (u8, u8),
    pub default_border: (u8, u8),
}

pub fn rgb((r, g, b): (u8, u8, u8)) -> Color {
    Color::RGB(r, g, b)
}

/// Two 16x16 grids of 8-pixel-wide glyphs (8 or 12 rows high, as the
/// machine's cells are), white on transparent, tinted when drawn: the
/// character set in use, then below it the machine's other set (for the
/// a screen where each character has its own).
/// The height of the atlas's third grid: 16 rows of 8-pixel glyphs.
const PANEL_HEIGHT: usize = 16 * 8;

type BlockColors = [Option<(Color, Color)>; 256];

thread_local! {
    /// Each code's own colours (ink, paper) on the current machine: the
    /// CoCo's graphics blocks. Set whenever the atlas is built.
    static BLOCK_COLORS: std::cell::Cell<BlockColors> = const { std::cell::Cell::new([None; 256]) };
}

pub fn build_atlas<'a>(
    creator: &'a TextureCreator<WindowContext>,
    machine: &dyn Machine,
) -> Result<Texture<'a>, String> {
    let mut colors: BlockColors = [None; 256];
    for code in 0..=255u8 {
        colors[usize::from(code)] = machine.cell_colors(code).map(|(i, p)| (rgb(i), rgb(p)));
    }
    BLOCK_COLORS.with(|c| c.set(colors));
    let rows = machine.glyph_height();
    // Then a third grid of 8-row glyphs, the machine's panel characters
    // (see [`Machine::panel_glyph`]).
    let height = 32 * rows + PANEL_HEIGHT;
    let mut tex = creator
        .create_texture_static(PixelFormatEnum::RGBA32, 128, height as u32)
        .map_err(|e| e.to_string())?;
    let mut px = vec![0u8; 128 * height * 4];
    let other = (machine.charset() + 1) % machine.charsets().len().max(1);
    for half in 0..2 {
        for code in 0..=255u8 {
            let g = if half == 0 {
                machine.glyph(code)
            } else {
                machine.charset_glyph(other, code)
            };
            let (gx, gy) = (
                (code as usize % 16) * 8,
                half * 16 * rows + (code as usize / 16) * rows,
            );
            for (row, bits) in g.iter().enumerate().take(rows) {
                for col in 0..8 {
                    if bits & (0x80 >> col) != 0 {
                        let i = ((gy + row) * 128 + gx + col) * 4;
                        px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                    }
                }
            }
        }
    }
    for code in 0..=255u8 {
        let g = machine.panel_glyph(code);
        let (gx, gy) = (
            (code as usize % 16) * 8,
            32 * rows + (code as usize / 16) * 8,
        );
        for (row, bits) in g.iter().enumerate().take(8) {
            for col in 0..8 {
                if bits & (0x80 >> col) != 0 {
                    let i = ((gy + row) * 128 + gx + col) * 4;
                    px[i..i + 4].copy_from_slice(&[255, 255, 255, 255]);
                }
            }
        }
    }
    tex.update(None, &px, 128 * 4).map_err(|e| e.to_string())?;
    tex.set_blend_mode(BlendMode::BLEND);
    Ok(tex)
}

/// Draws cells on a grid of `cell_w` x `cell` pixels, offset by
/// `origin_x`. (Cells are square except for 80-column screens, whose
/// characters are half as wide.)
pub struct Grid<'c, 't> {
    pub canvas: &'c mut Canvas<Window>,
    pub atlas: &'c mut Texture<'t>,
    /// Cell height.
    pub cell: u32,
    pub cell_w: u32,
    pub origin_x: i32,
    /// Y pixel of row 0 (below the menu bar).
    pub origin_y: i32,
}

impl Grid<'_, '_> {
    fn rect(&self, col: usize, row: usize, cols: usize) -> Rect {
        Rect::new(
            self.origin_x + (col as u32 * self.cell_w) as i32,
            self.origin_y + (row as u32 * self.cell) as i32,
            self.cell_w * cols as u32,
            self.cell,
        )
    }

    /// How many rows of pixels a glyph has (the atlas holds 32 of them
    /// stacked: 16 per character set, two sets).
    fn glyph_rows(&self) -> u32 {
        ((self.atlas.query().height - PANEL_HEIGHT as u32) / 32).max(1)
    }

    /// Underline the cell at (col, row): its bottom pixel row.
    pub fn underline(&mut self, col: usize, row: usize, color: Color) {
        let r = self.rect(col, row, 1);
        let h = (self.cell / self.glyph_rows()).max(1);
        self.canvas.set_draw_color(color);
        let _ = self.canvas.fill_rect(Rect::new(
            r.x(),
            r.y() + (self.cell - h) as i32,
            r.width(),
            h,
        ));
    }

    pub fn fill(&mut self, col: usize, row: usize, cols: usize, color: Color) {
        let r = self.rect(col, row, cols);
        self.canvas.set_draw_color(color);
        let _ = self.canvas.fill_rect(r);
    }

    /// Draw codes starting at (col, row) in `fg` (background untouched).
    pub fn codes(&mut self, col: usize, row: usize, codes: &[u8], fg: Color) {
        self.codes_in(col, row, codes, fg, false);
    }

    /// Draw codes in `fg`, except those that have colours of their own on
    /// this machine (the CoCo's graphics blocks), which are drawn in
    /// those on their own paper. For the panels' text boxes.
    pub fn machine_codes(&mut self, col: usize, row: usize, codes: &[u8], fg: Color) {
        let colors = BLOCK_COLORS.with(std::cell::Cell::get);
        for (i, &code) in codes.iter().enumerate() {
            match colors[usize::from(code)] {
                Some((ink, paper)) => {
                    self.fill(col + i, row, 1, paper);
                    self.codes(col + i, row, &[code], ink);
                }
                None => self.codes(col + i, row, &[code], fg),
            }
        }
    }

    /// The same, from the machine's other character set if `other`.
    pub fn codes_in(&mut self, col: usize, row: usize, codes: &[u8], fg: Color, other: bool) {
        self.atlas.set_color_mod(fg.r, fg.g, fg.b);
        let rows = self.glyph_rows() as i32;
        let top = if other { 16 * rows } else { 0 };
        // Square cells (the panels') get the machine's 8-row characters
        // where its screen's are taller, so they fill the cell and aren't
        // squashed or small.
        if self.cell_w == self.cell && rows > 8 {
            let base = 32 * rows;
            for (i, &code) in codes.iter().enumerate() {
                let src = Rect::new((code as i32 % 16) * 8, base + (code as i32 / 16) * 8, 8, 8);
                let dst = self.rect(col + i, row, 1);
                let _ = self.canvas.copy(self.atlas, src, dst);
            }
            return;
        }
        for (i, &code) in codes.iter().enumerate() {
            let src = Rect::new(
                (code as i32 % 16) * 8,
                top + (code as i32 / 16) * rows,
                8,
                rows as u32,
            );
            let mut dst = self.rect(col + i, row, 1);
            // A glyph taller than it is wide (the 32 column screen's 8 x 12)
            // in a cell wider than that (a panel's square ones) keeps its
            // proportions, centred, rather than being squashed.
            let natural = (self.cell * 8 / rows as u32).max(1);
            if dst.width() > natural {
                dst = Rect::new(
                    dst.x() + ((dst.width() - natural) / 2) as i32,
                    dst.y(),
                    natural,
                    dst.height(),
                );
            }
            let _ = self.canvas.copy(self.atlas, src, dst);
        }
    }
}
