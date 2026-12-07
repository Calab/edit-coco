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
        let mut set = font::set_from_outline(file)?;
        font::break_pipe(&mut set);
        *slot = set;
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
            // 32 columns, as on the 40/80 screens, 94-96 are the up arrow,
            // left arrow and caret. In the inverse set 96-127 are the inverse
            // of 64-95: 96 is an inverse @, 123-125 inverse [ \ ] and 126 an inverse
            // up arrow.
            0x60 if self.model.vdg && i == INVERSE => set[64].map(|row| !row),
            0x7E if self.model.vdg && i == INVERSE => set[font::UP_ARROW].map(|row| !row),
            0x7B..=0x7D if self.model.vdg && i == INVERSE => {
                set[usize::from(code) - 32].map(|row| !row)
            }
            0x20..=0x7E if self.model.vdg => set[font::ascii_slot(code)],
            0x20..=0x7E => font::crop8(&set[font::ascii_slot(code)]),
            // 127 on 32 columns: an underscore in the lower case set, the
            // inverse set's left arrow in the inverse one.
            0x7F if self.model.vdg && i == LOWERCASE => set[95],
            0x7F if self.model.vdg => set[font::LEFT_ARROW].map(|row| !row),
            0x80..=0xFF if self.model.vdg => font::block(code & 15),
            // 40 and 80 columns: $80-$9F are accented characters, $A0-$FF
            // the ASCII characters for the byte less 128 (not graphics).
            0x80..=0x9F => font::crop8_accented(&set[usize::from(code)]),
            0xA0..=0xFE => font::crop8(&set[font::ascii_slot(code - 128)]),
            // The CoCo 3 draws a bar along the bottom for 127 (and 255).
            0x7F => font::BAR8,
            0xFF => font::BAR8,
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
            // The inverse set's characters sit on rows 3-9 of the 12, two
            // lower than the lower case set's (rows 1-7): cutting them
            // like the others would lose a row.
            0x20..=0x7E if self.charset == INVERSE => {
                let mut g = [0u8; GLYPH_ROWS];
                g[..8].copy_from_slice(&set[usize::from(code)][3..11]);
                g
            }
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

    /// Bytes $80-$9F go to the clipboard and exports as their accented
    /// characters (the same on every screen, so a character copied from 40
    /// columns pastes into 32 as the graphics block). Every other byte
    /// outside ASCII stays in the Private Use Area: converting $A0-$FF to
    /// the look-alike ASCII would not come back.
    fn char_for_code(&self, code: u8) -> char {
        match code {
            0x20..=0x7E => code as char,
            _ => crate::chars::accented(code)
                .unwrap_or_else(|| char::from_u32(0xE000 + u32::from(code)).expect("private use")),
        }
    }

    fn code_for_char(&self, c: char) -> Option<u8> {
        match c as u32 {
            0x20..=0x7E => Some(c as u8),
            n @ 0xE000..=0xE0FF => Some((n - 0xE000) as u8),
            _ => crate::chars::code_for_unicode(c),
        }
    }

    /// Standard export: the accented characters as themselves, the
    /// other bytes outside ASCII as `?` (counted).
    fn export_standard(&self, line: &[u8]) -> (String, usize) {
        let mut lost = 0;
        let s = line
            .iter()
            .map(|&c| match c {
                0x20..=0x7E => c as char,
                _ => crate::chars::accented(c).unwrap_or_else(|| {
                    lost += 1;
                    '?'
                }),
            })
            .collect();
        (s, lost)
    }

    fn is_control(&self, code: u8) -> bool {
        code < 0x20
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

    /// Graphics blocks (32 columns) draw in the colour in their code, on
    /// black.
    fn cell_colors(&self, code: u8) -> Option<(palette::Rgb, palette::Rgb)> {
        (self.model.vdg && code >= 0x80)
            .then(|| (palette::VDG[usize::from(code >> 4) & 7], (0, 0, 0)))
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
        if (0x20..0x7F).contains(&c)
            || (!self.model.vdg && c == 0x7F)
            || (self.model.vdg && c >= 0x80)
        {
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
        // Bytes of $80 or more are characters here, not blocks.
        assert_eq!(m.cell_colors(0xFF), None);
        assert_eq!(m.glyph(0xC1), m.glyph(b'A'));
        assert_eq!(m.glyph(0xA1), m.glyph(b'!'));
        assert_eq!(m.glyph(0x80), m.charset_glyph(0, 0x80));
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

#[cfg(test)]
mod accent_tests {
    use super::*;
    use crate::model::{COCO_32, COCO_40};

    const WITH_T: &[u8] = include_bytes!("../../../assets/fonts/hotcoco/HotCoCoWithT.ttf");

    #[test]
    fn characters_round_trip_between_bytes_and_unicode() {
        let m = Coco::new(&COCO_40);
        for b in 0..=255u8 {
            assert_eq!(m.code_for_char(m.char_for_code(b)), Some(b), "byte {b:#X}");
        }
        // $80-$9F are real letters, $A0-$FF stay private.
        assert_eq!(m.char_for_code(0x82), 'é');
        assert_eq!(m.char_for_code(0xA1), '\u{E0A1}');
        assert_eq!(m.char_for_code(0x7F), '\u{E07F}');
        // Pasted letters: the CoCo's own, the nearest, or nothing.
        assert_eq!(m.code_for_char('Ó'), Some(0x90));
        assert_eq!(m.code_for_char('ñ'), Some(b'n'));
        assert_eq!(m.code_for_char('\u{2019}'), Some(b'\''));
        assert_eq!(m.code_for_char('€'), None);
        // The standard export keeps the letters and loses the rest.
        assert_eq!(
            m.export_standard(&[0x82, b'a', 0xA1]),
            ("éa?".to_string(), 1)
        );
        assert_eq!(m.export_unicode(&[0x82, 0xA1]), "é\u{E0A1}");
    }

    #[test]
    fn byte_127_on_32_columns_is_an_underscore_or_an_inverse_left_arrow() {
        let mut m = Coco::new(&COCO_32);
        m.set_builtin_outline(0, WITH_T).unwrap();
        m.set_builtin_outline(
            1,
            include_bytes!("../../../assets/fonts/hotcoco/HotCoCo.ttf"),
        )
        .unwrap();
        let set = font::set_from_outline(WITH_T).unwrap();
        assert_eq!(m.charset_glyph(0, 0x7F), set[95], "the font's underscore");
        let inverse = m.charset_glyph(1, 0x7F);
        assert!(inverse.iter().any(|&r| r != 0));
        assert_eq!(inverse[0], 0xFF, "inverse: the cell's blank rows are lit");
    }

    #[test]
    fn thirty_two_columns_match_for_94_to_96_and_123_to_125() {
        let mut m = Coco::new(&COCO_32);
        let outline = include_bytes!("../../../assets/fonts/hotcoco/HotCoCoWithT.ttf");
        m.set_builtin_outline(0, outline).unwrap();
        m.set_builtin_outline(
            1,
            include_bytes!("../../../assets/fonts/hotcoco/HotCoCo.ttf"),
        )
        .unwrap();
        let set = font::set_from_outline(outline).unwrap();
        assert_eq!(m.charset_glyph(0, 94), set[font::UP_ARROW]);
        assert_eq!(m.charset_glyph(0, 95), set[font::LEFT_ARROW]);
        assert_eq!(m.charset_glyph(0, 96), set[94]);
        // Lower case: braces and the bar as they are; inverse: the inverse
        // of [ \ ].
        assert_eq!(m.charset_glyph(0, b'{'), set[usize::from(b'{')]);
        for (code, plain) in [(b'{', b'['), (b'|', b'\\'), (b'}', b']')] {
            let inverse = m.charset_glyph(1, code);
            let bracket = m.charset_glyph(1, plain);
            assert_eq!(inverse, bracket.map(|row| !row));
        }
    }

    #[test]
    fn inverse_96_and_126_and_the_broken_pipe() {
        let mut m = Coco::new(&COCO_32);
        m.set_builtin_outline(0, WITH_T).unwrap();
        m.set_builtin_outline(
            1,
            include_bytes!("../../../assets/fonts/hotcoco/HotCoCo.ttf"),
        )
        .unwrap();
        assert_eq!(
            m.charset_glyph(1, 0x60),
            m.charset_glyph(1, b'@').map(|r| !r)
        );
        let up = m.charset_glyph(1, 94);
        assert_eq!(m.charset_glyph(1, 0x7E), up.map(|r| !r));
        // The pipe has a gap in the middle (lower case, 40 and 80 columns).
        let pipe = m.charset_glyph(0, b'|');
        assert_eq!((pipe[3], pipe[4], pipe[5]), (0x08, 0, 0x08));
        let m40 = {
            let mut m = Coco::new(&COCO_40);
            m.set_builtin_outline(0, WITH_T).unwrap();
            m
        };
        let pipe = m40.glyph(b'|');
        assert_eq!((pipe[2], pipe[3], pipe[4]), (0x08, 0, 0x08));
    }

    #[test]
    fn bytes_80_to_9f_are_accented_characters_on_40_columns() {
        let mut m = Coco::new(&COCO_40);
        m.set_builtin_outline(0, WITH_T).unwrap();
        // Every accented character is in the font and different from a
        // blank, and from the others.
        let glyphs: Vec<_> = (0x80..=0x9Fu8).map(|b| m.glyph(b)).collect();
        for (i, g) in glyphs.iter().enumerate() {
            assert_ne!(*g, [0; 12], "byte {:#X} is blank", 0x80 + i);
        }
        for (i, g) in glyphs.iter().enumerate() {
            assert!(!glyphs[..i].contains(g), "byte {:#X} repeats", 0x80 + i);
        }
        assert_eq!(m.glyph(0xE1), m.glyph(b'a'));
        // Accents touch their letters: no blank row between inked rows.
        for b in 0x80..=0x9Fu8 {
            let g = m.glyph(b);
            let (first, last) = (
                g.iter().position(|&r| r != 0).unwrap(),
                g.iter().rposition(|&r| r != 0).unwrap(),
            );
            assert!(g[first..=last].iter().all(|&r| r != 0), "byte {b:#X}");
        }
        // The CoCo 3's up arrow, left arrow and caret before `a`.
        let set = font::set_from_outline(WITH_T).unwrap();
        assert_eq!(m.glyph(94), font::crop8(&set[font::UP_ARROW]));
        assert_eq!(m.glyph(95), font::crop8(&set[font::LEFT_ARROW]));
        assert_eq!(m.glyph(96), font::crop8(&set[94]));
        assert_eq!(m.glyph(0xE0), m.glyph(96));
    }
}
