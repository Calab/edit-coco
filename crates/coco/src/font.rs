//! Character sets: 8x8 glyphs in screen-code order, as in the character
//! ROM.
//!
//! A character ROM holds each set as 128 characters and then the same 128
//! reversed. Only the first 128 are kept here; reversed glyphs are drawn
//! by inverting them, as the ROM's own are.

/// One character set: 128 glyphs of 8 bytes.
pub const SET_SIZE: usize = 128 * 8;

/// Placeholder glyphs, used until real fonts are built in: a hollow box
/// for every character but the blank ones (space and Shift+Space).
pub fn placeholder() -> Vec<u8> {
    const BOX: [u8; 8] = [0x7E, 0x42, 0x42, 0x42, 0x42, 0x42, 0x7E, 0x00];
    (0..128u8)
        .flat_map(|s| if s == 0x20 || s == 0x60 { [0; 8] } else { BOX })
        .collect()
}

/// The glyphs of character set `charset` (0 = Graphics, 1 = Mixed case)
/// from a font file. With `reversed` (a C64 or VIC-20 ROM, each set
/// followed by its reversed copy): a whole ROM (4096 bytes, both sets),
/// one set from it (2048 bytes, normal then reversed), or just its normal
/// characters (1024 bytes). Without (a PET ROM): both sets (2048 bytes),
/// or one (1024).
pub fn set_from_rom(file: &[u8], charset: usize, reversed: bool) -> Result<Vec<u8>, String> {
    let start = match file.len() {
        4096 => charset.min(1) * 2048,
        2048 if !reversed => charset.min(1) * 1024,
        2048 | 1024 => 0,
        n => {
            return Err(format!(
                "not a character ROM ({n} bytes; expected 1024, 2048 or 4096)"
            ));
        }
    };
    Ok(file[start..start + SET_SIZE].to_vec())
}

/// Is this an outline font file (TrueType or OpenType) rather than a
/// bitmap character ROM? Character ROMs are 1024, 2048 or 4096 bytes, so
/// the file's first four bytes tell them apart.
pub fn is_outline_font(file: &[u8]) -> bool {
    file.len() > 4096 && matches!(&file[..4], [0, 1, 0, 0] | b"true" | b"OTTO" | b"ttcf")
}

/// The glyphs of one character set drawn from an outline font: 128 glyphs
/// of 8 bytes, as `set_from_rom` gives, taking screen code `n` from code
/// point `first + n`. Each is drawn 8 pixels high and kept where it
/// falls on an 8 x 8 grid, pixels on where the coverage is over half (a
/// pixel font such as Pet Me comes out exactly). A code point the font
/// lacks is left blank.
pub fn set_from_outline(file: &[u8], first: u32) -> Result<Vec<u8>, String> {
    let font = fontdue::Font::from_bytes(file, fontdue::FontSettings::default())
        .map_err(|e| format!("not a usable font file ({e})"))?;
    let ascent = font
        .horizontal_line_metrics(8.0)
        .map_or(7, |m| m.ascent.round() as i32);
    let mut set = vec![0u8; SET_SIZE];
    for n in 0..128u32 {
        let Some(c) = char::from_u32(first + n) else {
            continue;
        };
        if font.lookup_glyph_index(c) == 0 {
            continue;
        }
        let (m, bitmap) = font.rasterize(c, 8.0);
        let top = ascent - m.height as i32 - m.ymin;
        for y in 0..m.height {
            for x in 0..m.width {
                let (px, py) = (x as i32 + m.xmin, y as i32 + top);
                if bitmap[y * m.width + x] > 127 && (0..8).contains(&px) && (0..8).contains(&py) {
                    set[n as usize * 8 + py as usize] |= 0x80 >> px;
                }
            }
        }
    }
    Ok(set)
}

/// The glyph for screen code `s` (bit 7 = reversed) in `set`.
pub fn glyph(set: &[u8], s: u8) -> [u8; 8] {
    let i = usize::from(s & 0x7F) * 8;
    let mut g: [u8; 8] = set[i..i + 8].try_into().unwrap();
    if s & 0x80 != 0 {
        for row in &mut g {
            *row = !*row;
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_rom_sizes() {
        let mut rom = vec![0u8; 4096];
        rom[2048] = 0xAA;
        assert_eq!(set_from_rom(&rom, 0, true).unwrap()[0], 0);
        assert_eq!(set_from_rom(&rom, 1, true).unwrap()[0], 0xAA);
        assert_eq!(set_from_rom(&rom[2048..], 0, true).unwrap()[0], 0xAA);
        assert_eq!(set_from_rom(&rom[..1024], 1, true).unwrap().len(), SET_SIZE);
        assert!(set_from_rom(&rom[..1000], 0, true).is_err());
        // A PET ROM: two plain sets of 1024.
        let mut pet = vec![0u8; 2048];
        pet[1024] = 0x55;
        assert_eq!(set_from_rom(&pet, 1, false).unwrap()[0], 0x55);
        assert_eq!(set_from_rom(&pet, 0, false).unwrap()[0], 0);
    }

    const PETME64: &[u8] = include_bytes!("../../../assets/fonts/Pet-Me/PetMe64.ttf");
    const PETME: &[u8] = include_bytes!("../../../assets/fonts/Pet-Me/PetMe.ttf");

    #[test]
    fn outline_fonts_are_told_from_roms() {
        assert!(is_outline_font(PETME64));
        assert!(!is_outline_font(&[0u8; 4096]));
        assert!(!is_outline_font(&[0, 1, 0, 0, 0, 0]));
    }

    #[test]
    fn pet_me_draws_the_c64_set() {
        let graphics = set_from_outline(PETME64, 0xE000).unwrap();
        assert_eq!(graphics.len(), SET_SIZE);
        // Screen code 1 is A; 0 is @ (C64 ROM).
        assert_eq!(
            glyph(&graphics, 1),
            [0x18, 0x3C, 0x66, 0x7E, 0x66, 0x66, 0x66, 0]
        );
        assert_eq!(
            glyph(&graphics, 0),
            [0x3C, 0x66, 0x6E, 0x6E, 0x60, 0x62, 0x3C, 0]
        );
        assert_eq!(glyph(&graphics, 0x20), [0; 8]);
        let mixed = set_from_outline(PETME64, 0xE100).unwrap();
        // Mixed case: screen code 1 is a lower case a.
        assert_eq!(glyph(&mixed, 1), [0, 0, 0x3C, 0x06, 0x3E, 0x66, 0x3E, 0]);
    }

    #[test]
    fn pet_me_draws_the_vic20_pound() {
        // Screen code $1C: the VIC-20's pound, where the PET has a backslash.
        let vic = set_from_outline(PETME, 0xE200).unwrap();
        assert_eq!(
            glyph(&vic, 0x1C),
            [0x0C, 0x10, 0x10, 0x3C, 0x10, 0x70, 0x6E, 0]
        );
        let pet = set_from_outline(PETME, 0xE000).unwrap();
        assert_ne!(glyph(&pet, 0x1C), glyph(&vic, 0x1C));
    }

    #[test]
    fn a_bad_outline_font_is_an_error() {
        assert!(set_from_outline(&[1, 2, 3, 4, 5], 0xE000).is_err());
    }

    #[test]
    fn reversed_is_inverted() {
        let set = placeholder();
        assert_eq!(glyph(&set, 0x20), [0; 8]);
        assert_eq!(glyph(&set, 0xA0), [0xFF; 8]);
        let a = glyph(&set, 0x01);
        let ra = glyph(&set, 0x81);
        assert!(a.iter().zip(ra).all(|(n, r)| *n == !r));
    }
}
