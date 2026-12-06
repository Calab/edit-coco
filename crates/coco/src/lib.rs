//! CoCo support: the 32, 40 and 80 column screens, their character sets
//! and colours, the keyboard and the file formats.

pub mod basic;
pub mod chars;
pub mod font;
pub mod keyboard;
pub mod machine;
pub mod model;
pub mod palette;
pub mod screen;
pub mod text;

pub use machine::Coco;
pub use model::Model;

use retro_core::FileFormat;

/// The file formats, most specific first; plain text last. A program all
/// three BASICs can read opens as Color BASIC (Reopen As picks another).
pub static FORMATS: &[&dyn FileFormat] = &[
    &basic::CocoBasic {
        dialect: &basic::COLOR_BASIC,
        memory: &basic::COLOR_MEMORY,
    },
    &basic::CocoBasic {
        dialect: &basic::EXTENDED_BASIC,
        memory: &basic::EXTENDED_MEMORY,
    },
    &basic::CocoBasic {
        dialect: &basic::DISK_BASIC,
        memory: &basic::EXTENDED_MEMORY,
    },
    &screen::CocoScreen,
    &text::CocoText,
];
