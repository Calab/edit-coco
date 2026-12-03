//! The video modes the editor shows. Each is a system of its own, and a
//! document stays as it is when the window switches between them.

use retro_core::FileFormat;

pub struct Model {
    /// Settings key, e.g. "coco32".
    pub id: &'static str,
    /// Display name, e.g. "CoCo 32 columns".
    pub name: &'static str,
    /// Native screen width in characters.
    pub columns: usize,
    /// 32 columns: the VDG's 8 x 12 cells, eight colours with a green or
    /// orange screen. Otherwise the CoCo 3's 8 x 8 text cells, with an
    /// attribute for each character.
    pub vdg: bool,
    /// An 80-column screen: characters half as wide.
    pub narrow: bool,
    /// The file formats it reads and writes.
    pub formats: &'static [&'static dyn FileFormat],
}

impl std::fmt::Debug for Model {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(self.name)
    }
}

/// The 32-column screen (the VDG's text mode), 16 rows of 12 pixel rows.
pub static COCO_32: Model = Model {
    id: "coco32",
    name: "CoCo 32 Columns",
    columns: 32,
    vdg: true,
    narrow: false,
    formats: crate::FORMATS,
};

/// The CoCo 3's 40-column text screen.
pub static COCO_40: Model = Model {
    id: "coco40",
    name: "CoCo 40 Columns",
    columns: 40,
    vdg: false,
    narrow: false,
    formats: crate::FORMATS,
};

/// The CoCo 3's 80-column text screen: characters half as wide.
pub static COCO_80: Model = Model {
    id: "coco80",
    name: "CoCo 80 Columns",
    columns: 80,
    vdg: false,
    narrow: true,
    formats: crate::FORMATS,
};

/// Every model, in menu order.
pub static MODELS: [&Model; 3] = [&COCO_32, &COCO_40, &COCO_80];
