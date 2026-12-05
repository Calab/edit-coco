//! A CoCo as the editor sees it: its character codes, character sets,
//! screen width and colours. The differences between the video modes are
//! in [`crate::model`].
//!
//! The text holds the codes BASIC's PRINT takes: $20-$7E are ASCII, and
//! $80-$FF the 32-column screen's semigraphics blocks (the colour in bits
//! 4-6, the pattern in bits 0-3). Codes below $20 and $7F are controls,
//! shown blank.

use retro_core::machine::{AttrLook, CursorStyle};
use retro_core::machine::{GLYPH_ROWS, Glyph};
use retro_core::{FileFormat, Machine};

use crate::font::{self, Set};
use crate::model::Model;
use crate::palette;

/// The two character sets of the 32-column screen: one with lower case
/// letters, one that shows them as inverse capitals.
pub const LOWERCASE: usize = 0;
pub const INVERSE: usize = 1;

#[derive(Debug, Clone)]
pub struct Coco {
    model: &'static Model,
    charset: usize,
    /// The built-in sets (placeholders until [`Coco::set_builtin_outline`]).
    builtin: [Set; 2],
    /// Fonts loaded from files, in place of the built-in sets.
    fonts: [Option<Set>; 2],
    /// The 32-column screen's paper: orange rather than green.
    orange: bool,
    /// The 32-column screen with its colours swapped: light text on the
    /// dark.
    inverted: bool,
    /// 40 and 80 columns: the text and background colours (indexes into
    /// [`palette::RGB8`]), the same for the whole screen for now.
    text: u8,
    background: u8,
}

impl Coco {
    pub fn new(model: &'static Model) -> Self {
        Self {
            model,
            charset: LOWERCASE,
            builtin: [font::placeholder(), font::placeholder()],
            fonts: [None, None],
            orange: false,
            inverted: false,
            text: 0,
            background: 2,
        }
    }

    pub fn model(&self) -> &'static Model {
        self.model
    }

    /// Use an outline font (the HotCoCo layout) as built-in set `charset`.
    pub fn set_builtin_outline(&mut self, charset: usize, file: &[u8]) -> Result<(), String> {
        let slot = self
            .builtin
            .get_mut(charset)
            .ok_or("no such character set")?;
        *slot = font::set_from_outline(file)?;
        Ok(())
    }

    fn glyph_in(&self, charset: usize, code: u8) -> Glyph {
        // 40 and 80 columns always use the lower case set.
        let i = if self.model.vdg {
            charset.min(INVERSE)
        } else {
            0
        };
        let set = self.fonts[i].as_ref().unwrap_or(&self.builtin[i]);
        let blank = [0; GLYPH_ROWS];
        match code {
            0x20..=0x7E if self.model.vdg => set[usize::from(code)],
            0x20..=0x7E => font::crop8(&set[usize::from(code)]),
            0x80..=0xFF if self.model.vdg => font::block(code & 15),
            // Not on the 40 and 80 column screens, but they show as blocks
            // (the codes are in the text, and in the Find box).
            0x80..=0xFF => font::block8(code & 15),
            _ => blank,
        }
    }
}

impl Machine for Coco {
    fn name(&self) -> &'static str {
        self.model.name
    }

    fn glyph(&self, code: u8) -> Glyph {
        self.glyph_in(self.charset, code)
    }

    /// The 40 column characters (8 rows) for the panels; in 32 columns
    /// the 12-row glyphs cut down, and the graphics blocks too.
    fn panel_glyph(&self, code: u8) -> Glyph {
        if !self.model.vdg {
            return self.glyph(code);
        }
        let set = self.fonts[self.charset.min(INVERSE)]
            .as_ref()
            .unwrap_or(&self.builtin[self.charset.min(INVERSE)]);
        match code {
            0x20..=0x7E => font::crop8(&set[usize::from(code)]),
            0x80..=0xFF => font::block8(code & 15),
            _ => [0; GLYPH_ROWS],
        }
    }

    fn charset_glyph(&self, charset: usize, code: u8) -> Glyph {
        self.glyph_in(charset, code)
    }

    fn glyph_height(&self) -> usize {
        if self.model.vdg { GLYPH_ROWS } else { 8 }
    }

    fn load_font(&mut self, charset: usize, file: Option<&[u8]>) -> Result<(), String> {
        let slot = self.fonts.get_mut(charset).ok_or("no such character set")?;
        *slot = file.map(font::set_from_outline).transpose()?;
        Ok(())
    }

    fn charsets(&self) -> &'static [&'static str] {
        if self.model.vdg {
            &["Lower case", "Inverse"]
        } else {
            &["Lower case"]
        }
    }

    fn charset(&self) -> usize {
        self.charset
    }

    fn set_charset(&mut self, index: usize) {
        self.charset = if self.model.vdg {
            index.min(INVERSE)
        } else {
            0
        };
    }

    fn space(&self) -> u8 {
        b' '
    }

    fn is_control(&self, code: u8) -> bool {
        code < 0x20 || code == 0x7F
    }

    fn narrow_pixels(&self) -> bool {
        self.model.narrow
    }

    fn screen_columns(&self) -> usize {
        self.model.columns
    }

    fn left_margin(&self) -> usize {
        0
    }

    /// Letters as typed, so a name typed in either case reads as typed.
    fn ascii_code(&self, c: char) -> u8 {
        if (' '..='~').contains(&c) {
            c as u8
        } else {
            b'?'
        }
    }

    /// Graphics blocks draw in the colour in their code, on black.
    fn cell_colors(&self, code: u8) -> Option<(palette::Rgb, palette::Rgb)> {
        (code >= 0x80).then(|| (palette::VDG[usize::from(code >> 4) & 7], (0, 0, 0)))
    }

    /// 40 and 80 columns: the screen's text on its background.
    fn attr_default(&self) -> Option<u8> {
        (!self.model.vdg).then_some(self.background | self.text << 3)
    }

    /// A byte shows as its own code: printable ASCII, or (32 columns) a
    /// graphics block; controls are blank. On the 40 and 80 column screens
    /// a byte of $80 or more shows as the character for the byte less 128
    /// (in reverse video, see `screen_code_reversed`).
    fn code_for_screen_code(&self, s: u8) -> u8 {
        let c = if self.model.vdg { s } else { s & 0x7F };
        if (0x20..0x7F).contains(&c) || (self.model.vdg && c >= 0x80) {
            c
        } else {
            b' '
        }
    }

    fn screen_code_reversed(&self, s: u8) -> bool {
        !self.model.vdg && s >= 0x80
    }

    fn attr_name(&self, attr: u8) -> String {
        let n = palette::RGB8_NAMES;
        format!(
            "{} on {}{}{}",
            n[usize::from(attr >> 3 & 7)],
            n[usize::from(attr & 7)],
            if attr & 0x40 != 0 { " UL" } else { "" },
            if attr & 0x80 != 0 { " FLASH" } else { "" },
        )
    }

    /// Background in bits 0-2, foreground in 3-5, underline 6, flash 7.
    fn attr_look(&self, attr: u8) -> Option<AttrLook> {
        (!self.model.vdg).then(|| AttrLook {
            bg: palette::RGB8[usize::from(attr & 7)],
            fg: palette::RGB8[usize::from(attr >> 3 & 7)],
            underline: attr & 0x40 != 0,
            flash: attr & 0x80 != 0,
        })
    }

    /// 32 columns: a block that changes through the seven colours that
    /// aren't the paper; 40 and 80: a flashing underline.
    fn cursor_style(&self) -> CursorStyle {
        if !self.model.vdg {
            return CursorStyle::Underline;
        }
        let paper = if self.orange { 7 } else { 0 };
        CursorStyle::Cycle(
            (0..8)
                .filter(|&n| n != paper)
                .map(|n| palette::VDG[n])
                .collect(),
        )
    }

    fn options(&self) -> Vec<String> {
        // What each item cycles, not what it is now (Preferences shows that).
        if !self.model.vdg {
            return vec!["Text Color".into(), "Background Color".into()];
        }
        vec!["Orange/Green Screen".into(), "Normal/Inverse Colors".into()]
    }

    fn option_choices(&self) -> Vec<(String, Vec<String>)> {
        let names = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
        if !self.model.vdg {
            return vec![
                ("Text color".into(), names(&palette::RGB8_NAMES)),
                ("Background color".into(), names(&palette::RGB8_NAMES)),
            ];
        }
        vec![
            ("Screen".into(), names(&["Green", "Orange"])),
            ("Colors".into(), names(&["Normal", "Inverted"])),
        ]
    }

    fn cycle_option(&mut self, n: usize) {
        if !self.model.vdg {
            match n {
                0 => self.text = (self.text + 1) % 8,
                1 => self.background = (self.background + 1) % 8,
                _ => {}
            }
            return;
        }
        match n {
            0 => self.orange = !self.orange,
            1 => self.inverted = !self.inverted,
            _ => {}
        }
    }

    fn option_values(&self) -> Vec<u8> {
        if self.model.vdg {
            vec![u8::from(self.orange), u8::from(self.inverted)]
        } else {
            vec![self.text, self.background]
        }
    }

    fn set_option_values(&mut self, values: &[u8]) {
        if !self.model.vdg {
            self.text = values.first().map_or(0, |&v| v % 8);
            self.background = values.get(1).map_or(2, |&v| v % 8);
        } else {
            self.orange = values.first().is_some_and(|&v| v != 0);
            self.inverted = values.get(1).is_some_and(|&v| v != 0);
        }
    }

    /// 32 columns: dark text on the green or orange paper (or the paper
    /// colour on the dark, inverted), with the dark border. 40 and 80
    /// columns: the chosen text colour (black) on the chosen background
    /// (green).
    fn screen_look(&self) -> Option<[palette::Rgb; 3]> {
        Some(if !self.model.vdg {
            let bg = palette::RGB8[usize::from(self.background)];
            [palette::RGB8[usize::from(self.text)], bg, bg]
        } else {
            let (paper, dark) = (palette::paper(self.orange), palette::dark(self.orange));
            if self.inverted {
                [paper, dark, dark]
            } else {
                [dark, paper, dark]
            }
        })
    }

    fn formats(&self) -> &'static [&'static dyn FileFormat] {
        self.model.formats
    }

    fn looks_like_pc_text(&self, bytes: &[u8]) -> bool {
        crate::text::looks_like_pc_text(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{COCO_32, COCO_40, COCO_80};

    #[test]
    fn graphics_blocks_carry_their_colour() {
        let m = Coco::new(&COCO_32);
        assert_eq!(m.cell_colors(0x80), Some((palette::VDG[0], (0, 0, 0))));
        assert_eq!(m.cell_colors(0xFF).unwrap().0, palette::VDG[7]);
        assert_eq!(m.cell_colors(0xC5).unwrap().0, palette::VDG[4]);
        assert_eq!(m.cell_colors(b'A'), None);
        assert_eq!(m.glyph(0x8F), [0xFF; 12]);
        assert_eq!(m.glyph(0x80), [0; 12]);
    }

    #[test]
    fn hex_view_shows_high_bytes_reversed_on_40_and_80_columns() {
        let m = Coco::new(&COCO_40);
        assert_eq!(
            (m.code_for_screen_code(0xC1), m.screen_code_reversed(0xC1)),
            (b'A', true)
        );
        assert_eq!(
            (m.code_for_screen_code(0xA0), m.screen_code_reversed(0xA0)),
            (b' ', true)
        );
        assert_eq!(
            (m.code_for_screen_code(b'A'), m.screen_code_reversed(b'A')),
            (b'A', false)
        );
        // The 32 column screen shows the graphics block, not reversed.
        let v = Coco::new(&COCO_32);
        assert_eq!(
            (v.code_for_screen_code(0xC1), v.screen_code_reversed(0xC1)),
            (0xC1, false)
        );
    }

    #[test]
    fn eighty_columns_are_narrow_and_eight_rows() {
        let m = Coco::new(&COCO_80);
        assert!(m.narrow_pixels());
        assert_eq!(m.glyph_height(), 8);
        assert_eq!(m.options().len(), 2);
        // Blocks typed in the 32 column screen still show here.
        assert_eq!(m.cell_colors(0xFF).unwrap().0, palette::VDG[7]);
        assert_eq!(m.glyph(0xFF)[..8], [0xFF; 8]);
        assert_eq!(m.glyph(0x81)[0], 0);
        assert_eq!(m.glyph(0x81)[7], 0x0F);
        // Black on green until changed.
        assert_eq!(
            m.screen_look().unwrap()[..2],
            [palette::RGB8[0], palette::RGB8[2]]
        );
    }

    #[test]
    fn options_cycle_and_keep_their_values() {
        let mut m = Coco::new(&COCO_32);
        let green = m.screen_look().unwrap();
        m.cycle_option(0);
        m.cycle_option(1);
        assert_eq!(m.option_values(), vec![1, 1]);
        assert_ne!(m.screen_look().unwrap(), green);
        let mut other = Coco::new(&COCO_32);
        other.set_option_values(&m.option_values());
        assert_eq!(other.screen_look(), m.screen_look());
    }
}
