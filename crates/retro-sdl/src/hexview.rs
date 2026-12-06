//! The hex view: the bytes the document would be saved as, in rows of
//! an address, eight bytes in hex and the bytes as the machine's own
//! characters, as writing the bytes to the screen would show them.
//! Read-only.

use crate::app::App;

/// One screen row: its codes, and how many of the first are the address.
/// `reversed` marks the cells drawn in reverse video (see `hex_rows`),
/// one for each code.
pub struct HexRow {
    pub codes: Vec<u8>,
    pub reversed: Vec<bool>,
    /// Cells drawn in red (bytes with no plain character).
    pub control: Vec<bool>,
    pub address: usize,
}

impl App {
    /// The bytes Save would write now, and whether they are a tokenized
    /// program (which starts with its load address, and is shown by
    /// memory address instead of file offset).
    fn hex_bytes(&self) -> (Vec<u8>, bool) {
        let text = self.sys.machine.text_format();
        let format = if self.format.can_encode() {
            self.format
        } else {
            text
        };
        let program = format.disk_file_type() == "PRG";
        let bytes = format
            .encode(&self.editor.doc)
            .map(|e| e.bytes)
            .unwrap_or_default();
        (bytes, program)
    }

    /// The hex view's screen rows for a screen `cols` wide. Eight bytes
    /// to a row (four on a 22 column screen); a row wider than the screen wraps.
    pub fn hex_rows(&self, cols: usize) -> Vec<HexRow> {
        let m = self.sys.machine.as_ref();
        let (bytes, program) = self.hex_bytes();
        let per_row = if m.screen_columns() == 22 { 4 } else { 8 };
        let text = |s: &str| -> Vec<u8> {
            s.chars()
                .map(|c| m.code_for_char(c).unwrap_or_else(|| m.space()))
                .collect()
        };
        let cols = cols.max(1);
        // Too narrow for the address, the bytes and the characters (the
        // 32 column screen): the address and bytes, or the bytes and the
        // characters, Tab switching between them.
        let narrow = cols < 5 + per_row * 3 + per_row;
        let mut out = Vec::new();
        let mut push = |codes: Vec<u8>, reversed: Vec<bool>, control: Vec<bool>, address: usize| {
            for (i, chunk) in codes.chunks(cols).enumerate() {
                out.push(HexRow {
                    codes: chunk.to_vec(),
                    reversed: reversed[i * cols..i * cols + chunk.len()].to_vec(),
                    control: control[i * cols..i * cols + chunk.len()].to_vec(),
                    address: if i == 0 { address } else { 0 },
                });
            }
        };
        let (load, data) = if program && bytes.len() >= 2 {
            (
                u16::from_le_bytes([bytes[0], bytes[1]]) as usize,
                &bytes[2..],
            )
        } else {
            (0, &bytes[..])
        };
        if program && bytes.len() >= 2 {
            let t = text(&format!("Loads at ${load:04X}"));
            push(t.clone(), vec![false; t.len()], vec![false; t.len()], 0);
        }
        if data.is_empty() {
            let t = text("(no bytes)");
            push(t.clone(), vec![false; t.len()], vec![false; t.len()], 0);
        }
        for (n, row) in data.chunks(per_row).enumerate() {
            let at = (load + n * per_row) & 0xFFFF;
            let show_address = !(narrow && self.hex_chars);
            let show_chars = !narrow || self.hex_chars;
            let mut codes = if show_address {
                text(&format!("{at:04X} "))
            } else {
                Vec::new()
            };
            for (i, b) in row.iter().enumerate() {
                if i > 0 {
                    codes.push(m.space());
                }
                codes.extend(text(&format!("{b:02X}")));
            }
            if !show_chars {
                let none = vec![false; codes.len()];
                push(codes, none.clone(), none, 4);
                continue;
            }
            // Short last row: the characters stay in their column.
            for _ in row.len()..per_row {
                codes.extend([m.space(); 3]);
            }
            codes.push(m.space());
            // The characters are what writing each byte to the screen
            // would show (the byte is a screen code, not a host character).
            let mut reversed = vec![false; codes.len()];
            // Bytes with no plain character. $00-$1F: reversed red, as the byte
            // + 64. 40/80 columns also: $80-$9F reversed red as the byte
            // - 64; $A0-$FF red as the byte - 128 (on 32 columns those are
            // graphics blocks).
            let wide = m.screen_code_reversed(0x80);
            // (character code, reversed, red)
            let cell = |b: u8| -> (u8, bool, bool) {
                match (wide, b) {
                    (_, 0..=0x1F) => (b + 64, true, true),
                    (true, 0x80..=0x9F) => (b - 64, true, true),
                    (true, 0xA0..=0xFF) => (b - 128, false, true),
                    _ => (b, false, false),
                }
            };
            let cells: Vec<(u8, bool, bool)> = row.iter().map(|&b| cell(b)).collect();
            let mut red = vec![false; codes.len()];
            codes.extend(cells.iter().map(|c| m.code_for_screen_code(c.0)));
            reversed.extend(cells.iter().map(|c| c.1));
            red.extend(cells.iter().map(|c| c.2));
            push(codes, reversed, red, if show_address { 4 } else { 0 });
        }
        out
    }

    /// The first and last addresses (or offsets) the view shows, if it
    /// shows any bytes.
    pub fn hex_range(&self) -> Option<(usize, usize)> {
        let (bytes, program) = self.hex_bytes();
        let (load, len) = if program && bytes.len() >= 2 {
            (
                u16::from_le_bytes([bytes[0], bytes[1]]) as usize,
                bytes.len() - 2,
            )
        } else {
            (0, bytes.len())
        };
        (len > 0).then(|| (load, (load + len - 1) & 0xFFFF))
    }

    /// The width of the widest row, in characters.
    pub fn hex_width(&self) -> usize {
        self.hex_rows(usize::MAX / 2)
            .iter()
            .map(|r| r.codes.len())
            .max()
            .unwrap_or(1)
    }

    /// How many bytes the view shows.
    pub fn hex_len(&self) -> usize {
        let (bytes, program) = self.hex_bytes();
        bytes.len().saturating_sub(if program { 2 } else { 0 })
    }
}

impl App {
    /// Scroll the hex view by `by` rows, staying within the file.
    pub fn hex_scroll(&mut self, by: isize, f: &crate::app::Frame) {
        let total = self.hex_rows(f.layout.text_cols).len();
        let last = total.saturating_sub(f.layout.rows);
        if let Some(top) = &mut self.hex {
            *top = (*top as isize + by).clamp(0, last as isize) as usize;
        }
    }

    /// A key in the hex view: true if it was used (or is one that would
    /// otherwise edit the hidden text); false lets it go on as a command.
    pub fn hex_key(
        &mut self,
        k: sdl2::keyboard::Keycode,
        ctrl: bool,
        alt: bool,
        f: &crate::app::Frame,
    ) -> bool {
        use sdl2::keyboard::Keycode as K;
        let page = f.layout.rows.saturating_sub(1).max(1) as isize;
        match k {
            K::ESCAPE => self.hex = None,
            // The 32 column screen: offsets or characters.
            K::TAB => self.hex_chars = !self.hex_chars,
            K::UP => self.hex_scroll(-1, f),
            K::DOWN => self.hex_scroll(1, f),
            K::PAGEUP => self.hex_scroll(-page, f),
            K::PAGEDOWN => self.hex_scroll(page, f),
            K::HOME => self.hex_scroll(isize::MIN / 2, f),
            K::END => self.hex_scroll(isize::MAX / 2, f),
            // Function keys act as usual.
            K::F1 | K::F2 | K::F3 | K::F4 | K::F5 | K::F6 | K::F7 | K::F8 | K::F9 | K::F10 => {
                return false;
            }
            // Ctrl shortcuts act as usual; so does Alt+letter, for the menus.
            _ if ctrl || alt => return false,
            _ => {}
        }
        true
    }
}
