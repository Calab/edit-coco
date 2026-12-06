//! Character sets: glyphs 8 pixels wide and 12 rows high (the 32-column
//! screen's cells), drawn from the HotCoCo fonts, and the 8-row version of
//! them for 40 and 80 columns.
//!
//! A set holds 160 glyphs: indexed by ASCII code ($20-$7E drawn from the
//! font) and, from 128, the accented characters the 40 and 80 column
//! screens show for bytes $80-$9F ([`ACCENTED`]). The 32-column screen's
//! graphics blocks ($80-$FF) are made by [`block`].

use retro_core::machine::{GLYPH_ROWS, Glyph};

/// One character set: glyphs for codes 0-127, then for bytes $80-$9F.
pub type Set = Vec<Glyph>;

/// The glyphs a set holds.
pub const SET_LEN: usize = 162;

/// Where a set keeps the up and left arrows, which the 40 and 80 column
/// screens show for ASCII 94 and 95 (see [`ascii_slot`]).
pub const UP_ARROW: usize = 160;
pub const LEFT_ARROW: usize = 161;

/// The set slot for ASCII code `c` on the 40 and 80 column screens: the CoCo
/// 3's font has an up arrow, a left arrow and a caret where ASCII has `^`,
/// `_` and a backtick.
pub fn ascii_slot(c: u8) -> usize {
    match c {
        94 => UP_ARROW,
        95 => LEFT_ARROW,
        96 => 94,
        c => usize::from(c),
    }
}

/// What the 40 and 80 column screens show for bytes $80-$9F (the bytes
/// $A0-$FF show the ASCII character for the byte less 128).
pub const ACCENTED: [char; 32] = [
    'Ç', 'ü', 'é', 'â', 'ä', 'à', 'å', 'ç', 'ê', 'ë', 'è', 'ï', 'î', 'ß', 'Ä', 'Å', //
    'Ó', 'æ', 'Æ', 'ô', 'ö', 'ø', 'û', 'ù', 'Ø', 'Ö', 'Ü', '§', '£', '±', '°', 'ƒ',
];

/// Placeholder glyphs, used until a font is loaded: a hollow box for
/// every printable character.
pub fn placeholder() -> Set {
    let mut boxed = [0u8; GLYPH_ROWS];
    boxed[1] = 0x7E;
    boxed[8] = 0x7E;
    for row in &mut boxed[2..8] {
        *row = 0x42;
    }
    (0..SET_LEN as u8)
        .map(|c| {
            if (0x21..0x7F).contains(&c) || c >= 0x80 {
                boxed
            } else {
                [0; GLYPH_ROWS]
            }
        })
        .collect()
}

/// Is this an outline font file (TrueType or OpenType)?
pub fn is_outline_font(file: &[u8]) -> bool {
    file.len() > 4 && matches!(&file[..4], [0, 1, 0, 0] | b"true" | b"OTTO" | b"ttcf")
}

/// The glyphs of a set drawn from an outline font laid out as the HotCoCo
/// fonts are: each ASCII character at its own code point, 12 pixels high
/// on an 8 x 12 grid, a pixel on where the coverage is over half (the
/// fonts are pixel fonts, so they come out exactly). A character the font
/// lacks is left blank.
pub fn set_from_outline(file: &[u8]) -> Result<Set, String> {
    let font = fontdue::Font::from_bytes(file, fontdue::FontSettings::default())
        .map_err(|e| format!("not a usable font file ({e})"))?;
    let ascent = font
        .horizontal_line_metrics(12.0)
        .map_or(8, |m| m.ascent.round() as i32);
    let mut set = vec![[0u8; GLYPH_ROWS]; SET_LEN];
    let chars = (0x20..0x7Fu32)
        .map(|n| (n, char::from_u32(n).expect("ASCII")))
        .chain(
            ACCENTED
                .iter()
                .enumerate()
                .map(|(i, &c)| (128 + i as u32, c)),
        )
        .chain([
            (UP_ARROW as u32, '\u{2191}'),
            (LEFT_ARROW as u32, '\u{2190}'),
        ]);
    for (n, c) in chars {
        if font.lookup_glyph_index(c) == 0 {
            continue;
        }
        let (m, bitmap) = font.rasterize(c, 12.0);
        let top = ascent - m.height as i32 - m.ymin;
        for y in 0..m.height {
            for x in 0..m.width {
                let (px, py) = (x as i32 + m.xmin, y as i32 + top);
                if bitmap[y * m.width + x] > 127
                    && (0..8).contains(&px)
                    && (0..GLYPH_ROWS as i32).contains(&py)
                {
                    set[n as usize][py as usize] |= 0x80 >> px;
                }
            }
        }
    }
    Ok(set)
}

/// The 8-row glyph the 40 and 80 column screens draw from a 12-row one:
/// the 5 x 7 character sits on rows 1-7 of the 12-row cell, with
/// descenders on rows 8 and 9. Rows 1-7 become rows 0-6, so every character
/// keeps its height and baseline; a descender gets the one row left (the
/// 12-row glyph's last, where its tail ends, or its first if that is
/// empty). (The real CoCo 3 has its own 8 x 8 font; this stands in for it.)
pub fn crop8(g: &Glyph) -> Glyph {
    let mut out = [0u8; GLYPH_ROWS];
    out[..7].copy_from_slice(&g[1..8]);
    out[7] = if g[9] != 0 { g[9] } else { g[8] };
    out
}

/// The CoCo's `|` has a break in the middle: blank the middle of the
/// bar (row 4 of 1-7), which is row 3 once cropped to 8 rows.
pub fn break_pipe(set: &mut Set) {
    set[usize::from(b'|')][4] = 0;
}

/// The bar along the bottom of the cell the 40 and 80 column screens draw
/// for 127 (and 255).
pub const BAR8: Glyph = [0, 0, 0, 0, 0, 0, 0, 0xFF, 0, 0, 0, 0];

/// The 8-row glyph for an accented character. The 12-row font leaves a
/// blank row between an accent and its letter; the CoCo 3's accents touch
/// the letter, so the blank rows between inked ones are closed up. A
/// capital's accent then keeps row 0 (the letter sits on row 7); anything
/// else moves up a row like [`crop8`], so its baseline matches the plain
/// characters. A glyph with a tail below the baseline (`ç`, `Ç`, `ƒ`) is
/// cropped by [`crop8`].
pub fn crop8_accented(g: &Glyph) -> Glyph {
    if g[8..].iter().any(|&r| r != 0) {
        return crop8(g);
    }
    let first = g[..8].iter().position(|&r| r != 0);
    let last = g[..8].iter().rposition(|&r| r != 0);
    let (Some(first), Some(last)) = (first, last) else {
        return [0; GLYPH_ROWS];
    };
    // The inked rows from the first to the last, blank rows between them
    // dropped, then the picture sits at the bottom of rows 0-7.
    let rows: Vec<u8> = g[first..=last]
        .iter()
        .copied()
        .filter(|&r| r != 0)
        .collect();
    let mut out = [0u8; GLYPH_ROWS];
    out[8 - rows.len()..8].copy_from_slice(&rows);
    if out[0] == 0 {
        // Not a capital with an accent: up one row, as crop8 does.
        out.copy_within(1..8, 0);
        out[7] = 0;
    }
    out
}

/// The same block in an 8-row cell (40 and 80 columns): four rows to each half.
pub fn block8(pattern: u8) -> Glyph {
    let b = block(pattern);
    let mut g = [0u8; GLYPH_ROWS];
    for (row, bits) in g.iter_mut().take(8).enumerate() {
        *bits = if row < 4 { b[0] } else { b[GLYPH_ROWS - 1] };
    }
    g
}

/// A semigraphics block (code $80-$FF; only the low four bits, the
/// pattern, matter here: the colour is drawn by the screen). Bit 0 is the
/// lower right quarter of the cell, bit 1 the lower left, bit 2 the upper
/// right and bit 3 the upper left.
pub fn block(pattern: u8) -> Glyph {
    let mut g = [0u8; GLYPH_ROWS];
    for (row, bits) in g.iter_mut().enumerate() {
        let (left, right) = if row < GLYPH_ROWS / 2 {
            (pattern & 8 != 0, pattern & 4 != 0)
        } else {
            (pattern & 2 != 0, pattern & 1 != 0)
        };
        *bits = if left { 0xF0 } else { 0 } | if right { 0x0F } else { 0 };
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    const WITH_T: &[u8] = include_bytes!("../../../assets/fonts/hotcoco/HotCoCoWithT.ttf");
    const INVERSE: &[u8] = include_bytes!("../../../assets/fonts/hotcoco/HotCoCo.ttf");

    #[test]
    fn blocks_follow_the_pattern_bits() {
        assert_eq!(block(0), [0; 12]);
        assert_eq!(block(15), [0xFF; 12]);
        let lr = block(1);
        assert_eq!((lr[0], lr[5], lr[6], lr[11]), (0, 0, 0x0F, 0x0F));
        let ul = block(8);
        assert_eq!((ul[0], ul[5], ul[6], ul[11]), (0xF0, 0xF0, 0, 0));
        assert_eq!(block(2)[11], 0xF0, "lower left");
        assert_eq!(block(4)[0], 0x0F, "upper right");
    }

    #[test]
    fn hotcoco_draws_a_5x7_a() {
        let set = set_from_outline(WITH_T).unwrap();
        let a = set[b'A' as usize];
        // Rows 1-7 of the 12-row cell, the character in columns 2-6.
        assert_eq!(a, [0, 0x08, 0x14, 0x22, 0x22, 0x3E, 0x22, 0x22, 0, 0, 0, 0]);
        assert_eq!(set[b' ' as usize], [0; 12]);
        // The underscore is a line on row 7; a lower case g has a tail.
        assert_ne!(set[b'g' as usize][9], 0);
    }

    #[test]
    fn the_inverse_font_fills_the_cell_for_lower_case() {
        let set = set_from_outline(INVERSE).unwrap();
        assert_eq!(set[b'a' as usize][0], 0xFF, "a is an inverse A");
        assert_ne!(set[b'A' as usize][0], 0xFF);
    }

    #[test]
    fn crop8_keeps_the_shape() {
        let set = set_from_outline(WITH_T).unwrap();
        let a = crop8(&set[b'A' as usize]);
        assert_eq!(&a[..7], &set[b'A' as usize][1..8]);
        // A descender keeps its baseline, and gets the last row.
        let g = crop8(&set[b'g' as usize]);
        assert_eq!(&g[..7], &set[b'g' as usize][1..8]);
        assert_eq!(g[7], set[b'g' as usize][9]);
        let p = crop8(&set[b'p' as usize]);
        assert_eq!(p[..5], set[b'p' as usize][1..6]);
    }

    #[test]
    fn a_bad_outline_font_is_an_error() {
        assert!(set_from_outline(&[1, 2, 3, 4, 5]).is_err());
        assert!(!is_outline_font(&[0u8; 100]));
        assert!(is_outline_font(WITH_T));
    }
}
