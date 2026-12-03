//! CoCo support: the 32, 40 and 80 column screens, their character sets
//! and colours, the keyboard and the file formats.

pub mod font;
pub mod keyboard;
pub mod machine;
pub mod model;
pub mod palette;
pub mod text;

pub use machine::Coco;
pub use model::Model;

use retro_core::FileFormat;

/// The file formats, most specific first; plain text last.
pub static FORMATS: &[&dyn FileFormat] = &[&text::CocoText];
