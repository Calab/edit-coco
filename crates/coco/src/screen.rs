//! `.SCR` files: a 40 or 80 column text document with its character
//! attributes.
//!
//! The file starts with `SCR` and the screen width (40 or 80). Then come
//! the lines: each character as two bytes, the character and its
//! attribute (background in bits 0-2, foreground in 3-5, underline 6,
//! flash 7), and a lone $0D ending the line. A carriage return never
//! occurs inside a line, so a $0D where a character should be is the line
//! end. An attribute of 0 is "the screen's own colours".

use retro_core::{Decoded, Document, Encoded, FileFormat, FileMeta};

use crate::text::CR;

const MAGIC: &[u8; 3] = b"SCR";

pub struct CocoScreen;

fn columns(bytes: &[u8]) -> Option<u8> {
    match bytes {
        [b'S', b'C', b'R', n @ (40 | 80), ..] => Some(*n),
        _ => None,
    }
}

impl FileFormat for CocoScreen {
    fn name(&self) -> &'static str {
        "CoCo screen"
    }

    fn status_name(&self) -> &'static str {
        "SCREEN"
    }

    fn extension(&self) -> &'static str {
        "SCR"
    }

    fn extensions(&self) -> &'static [&'static str] {
        &["SCR"]
    }

    fn detect(&self, bytes: &[u8]) -> bool {
        columns(bytes).is_some()
    }

    fn system_for(&self, bytes: &[u8], _current: &str) -> Option<&'static str> {
        columns(bytes).map(|n| if n == 80 { "coco80" } else { "coco40" })
    }

    /// Saved to a disk as a binary data file.
    fn disk_file_type(&self) -> &'static str {
        "DAT"
    }

    fn decode(&self, bytes: &[u8]) -> Result<Decoded, String> {
        let columns = columns(bytes).ok_or("not a CoCo screen file")?;
        let mut lines = vec![Vec::new()];
        let mut attrs = vec![Vec::new()];
        let mut body = bytes[4..].iter();
        let mut final_eol = false;
        while let Some(&c) = body.next() {
            final_eol = false;
            if c == CR {
                lines.push(Vec::new());
                attrs.push(Vec::new());
                final_eol = true;
            } else {
                // A character cut off before its attribute has none.
                let a = body.next().copied().unwrap_or(0);
                lines.last_mut().expect("a line").push(c);
                attrs.last_mut().expect("a line").push(a);
            }
        }
        if final_eol {
            // The last CR ended the last line, not a new empty one.
            lines.pop();
            attrs.pop();
        }
        Ok(Decoded {
            lines,
            final_eol,
            converted_from: None,
            meta: FileMeta {
                screen_columns: columns,
                attrs,
                ..FileMeta::default()
            },
        })
    }

    fn can_encode(&self) -> bool {
        true
    }

    fn encode(&self, doc: &Document) -> Result<Encoded, String> {
        let columns = doc.meta.screen_columns;
        if columns != 40 && columns != 80 {
            return Err("screens are saved from the 40 and 80 column modes; \
                 the 32 column screen has no attributes (save a text file)"
                .into());
        }
        let mut out = MAGIC.to_vec();
        out.push(columns);
        for (i, line) in doc.lines().iter().enumerate() {
            for (&c, &a) in line.iter().zip(doc.attr_line(i)) {
                out.push(if c == CR { b' ' } else { c });
                // Text with no attribute gets the screen's default one.
                out.push(if a == 0 { doc.meta.default_attr } else { a });
            }
            if i + 1 < doc.line_count() || doc.final_eol {
                out.push(CR);
            }
        }
        Ok(Encoded::clean(out))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use retro_core::Pos;

    fn doc(lines: &[&str], final_eol: bool) -> Document {
        let mut d = Document::from_lines(
            lines.iter().map(|l| l.as_bytes().to_vec()).collect(),
            final_eol,
        );
        d.meta.screen_columns = 40;
        d
    }

    #[test]
    fn lines_and_attributes_round_trip() {
        for final_eol in [true, false] {
            let mut d = doc(&["AB", "", "C "], final_eol);
            d.set_attr_range(Pos { line: 0, col: 1 }, Pos { line: 2, col: 1 }, 0x4A);
            let bytes = CocoScreen.encode(&d).unwrap().bytes;
            assert!(CocoScreen.detect(&bytes));
            let back = CocoScreen.decode(&bytes).unwrap();
            assert_eq!(back.lines, d.lines());
            assert_eq!(back.final_eol, final_eol);
            assert_eq!(back.meta.attrs, vec![vec![0, 0x4A], vec![], vec![0x4A, 0]]);
        }
    }

    #[test]
    fn text_without_attributes_gets_the_default_one() {
        let mut d = doc(&["AB"], true);
        d.meta.default_attr = 0x10;
        d.set_attr_range(Pos { line: 0, col: 1 }, Pos { line: 0, col: 2 }, 0x2A);
        let bytes = CocoScreen.encode(&d).unwrap().bytes;
        assert_eq!(&bytes[4..], b"A\x10B\x2A\x0D");
        let mut back = Document::from_lines(CocoScreen.decode(&bytes).unwrap().lines, true);
        back.set_attrs(CocoScreen.decode(&bytes).unwrap().meta.attrs);
        back.use_default_attr(0x10);
        assert_eq!(back.attr_line(0), [0, 0x2A]);
    }

    #[test]
    fn the_header_names_the_screen() {
        let mut d = doc(&["X"], true);
        d.meta.screen_columns = 80;
        let bytes = CocoScreen.encode(&d).unwrap().bytes;
        assert_eq!(&bytes[..4], b"SCR\x50");
        assert_eq!(CocoScreen.system_for(&bytes, "coco40"), Some("coco80"));
        assert!(!CocoScreen.detect(b"SCR\x20"));
        assert!(!CocoScreen.detect(b"10 PRINT"));
    }

    #[test]
    fn the_32_column_screen_has_no_screens() {
        let mut d = doc(&["X"], true);
        d.meta.screen_columns = 32;
        assert!(CocoScreen.encode(&d).is_err());
    }
}
