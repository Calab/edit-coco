//! The CoCo's colours.
//!
//! 32-column (VDG) mode has eight colours, in the order of the semigraphics
//! colour field: green, yellow, blue, red, white (buff), cyan, magenta and
//! orange. The screen is green or orange, and text is drawn in a dark
//! version of that colour rather than black. The CoCo 3's 40 and 80 column
//! modes use the eight digital RGB colours. The values are estimates and
//! can be adjusted here.

pub type Rgb = (u8, u8, u8);

/// The 32-column colours, in colour-field order.
pub const VDG: [Rgb; 8] = [
    (0x30, 0xE8, 0x30), // green
    (0xF0, 0xF0, 0x30), // yellow
    (0x30, 0x30, 0xF0), // blue
    (0xF0, 0x30, 0x30), // red
    (0xF0, 0xF0, 0xF0), // white (buff)
    (0x30, 0xE8, 0xE8), // cyan
    (0xF0, 0x30, 0xF0), // magenta
    (0xF8, 0x90, 0x20), // orange
];

/// Colour names for the status bar, in the same order.
pub const VDG_NAMES: [&str; 8] = ["GRN", "YEL", "BLU", "RED", "WHT", "CYN", "MAG", "ORG"];

/// The dark of the text on a green screen, and on an orange one.
pub const DARK_GREEN: Rgb = (0x00, 0x38, 0x00);
pub const DARK_ORANGE: Rgb = (0x3C, 0x14, 0x00);

/// The 32-column screen's background (the paper): green or orange.
pub fn paper(orange: bool) -> Rgb {
    VDG[if orange { 7 } else { 0 }]
}

/// The dark that text is drawn in on that paper.
pub fn dark(orange: bool) -> Rgb {
    if orange { DARK_ORANGE } else { DARK_GREEN }
}

/// The CoCo 3's eight colours in 40 and 80 column modes, by number (the
/// attribute byte's 3-bit colour fields).
pub const RGB8: [Rgb; 8] = [
    (0x00, 0x00, 0x00), // black
    (0x00, 0x00, 0xE0), // blue
    (0x00, 0xE0, 0x00), // green
    (0x00, 0xE0, 0xE0), // cyan
    (0xE0, 0x00, 0x00), // red
    (0xE0, 0x00, 0xE0), // magenta
    (0xE0, 0xE0, 0x00), // yellow
    (0xE0, 0xE0, 0xE0), // white
];

pub const RGB8_NAMES: [&str; 8] = ["BLK", "BLU", "GRN", "CYN", "RED", "MAG", "YEL", "WHT"];

pub const RGB8_FULL_NAMES: [&str; 8] = [
    "Black", "Blue", "Green", "Cyan", "Red", "Magenta", "Yellow", "White",
];
