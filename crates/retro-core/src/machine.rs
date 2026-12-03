//! The interface each target computer implements.

use crate::format::FileFormat;
use crate::tabs::TabStops;

/// What a file holds besides its lines, kept with the document and
/// written back when it's saved in the same format.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileMeta {
    /// Where a program loads in memory (a program file's first two
    /// bytes), if the file has one.
    pub load_address: Option<u16>,
    /// Bytes after the program (machine code, say), written back after it.
    pub trailer: Vec<u8>,
    /// The program's length in the file it was read from (without the
    /// load address and trailer), to tell whether the trailer moves.
    pub program_len: usize,
    /// The screen width (columns) a document was made for, if it matters
    /// to the format (a CoCo screen file); 0 if not known.
    pub screen_columns: u8,
    /// The attribute the screen gives text that has none (see
    /// [`Machine::attr_default`]), for a format that writes every
    /// character's attribute; 0 if there is none.
    pub default_attr: u8,
    /// Per-character attributes read from the file, for the document to
    /// take (one list per line).
    pub attrs: Vec<Vec<u8>>,
}

/// Result of decoding a file from disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decoded {
    /// Lines of machine codes, without line terminators.
    pub lines: Vec<Vec<u8>>,
    /// Whether the last line was followed by a terminator.
    pub final_eol: bool,
    /// Set when the file was converted from PC text (File > Import). The
    /// string is a short human-readable description for the status bar.
    pub converted_from: Option<String>,
    /// Anything else the file holds.
    pub meta: FileMeta,
}

/// An offer, after Import, to put a listing's lower case in capitals.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaseOffer {
    /// What the file is, e.g. "a BASIC program".
    pub what: &'static str,
    /// What is left as it is, e.g. "Strings, REM and DATA".
    pub kept: &'static str,
    /// The converted lines.
    pub lines: Vec<Vec<u8>>,
    /// How many lines change.
    pub changed: usize,
}

/// What a code in the text does to the characters after it, on machines
/// whose text carries colour and reverse codes (some machines).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeEffect {
    /// Text after it is drawn in this colour (a number in the machine's
    /// colour model).
    Colour(u8),
    ReverseOn,
    ReverseOff,
    /// A per-character attribute screen: underline, flash, and a character set
    /// (an index into [`Machine::charsets`]) for the characters after it.
    UnderlineOn,
    UnderlineOff,
    FlashOn,
    FlashOff,
    Charset(usize),
}

/// The most rows a character cell can have (the CoCo's 32-column screen
/// draws 8 x 12 cells), and one glyph: a byte per row, bit 7 the leftmost
/// pixel. A machine whose cells are shorter uses the first rows
/// ([`Machine::glyph_height`]).
pub const GLYPH_ROWS: usize = 12;
pub type Glyph = [u8; GLYPH_ROWS];

/// A colour as red, green and blue.
pub type Rgb = (u8, u8, u8);

/// How a character attribute draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttrLook {
    pub fg: Rgb,
    pub bg: Rgb,
    pub underline: bool,
    pub flash: bool,
}

/// How the text cursor looks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CursorStyle {
    /// A flashing block with the character under it inverted.
    Block,
    /// A block that always shows and changes through these colours (the
    /// CoCo's 32-column cursor), with the character still readable.
    Cycle(Vec<(u8, u8, u8)>),
    /// A flashing underline, the character left as it is.
    Underline,
}

pub trait Machine {
    /// Short display name, e.g. "CoCo 32 Columns".
    fn name(&self) -> &'static str;

    /// The glyph shown for a machine code: one byte per row, bit 7 is the
    /// leftmost pixel, 8 pixels wide and [`Machine::glyph_height`] rows
    /// high (the rest are zero). Inverse/reverse video is part of the glyph.
    fn glyph(&self, code: u8) -> Glyph;

    /// How many rows tall a character cell is: 8, or 12 for the CoCo's
    /// 32-column screen.
    /// The glyph for a code as drawn in the editor's panels (file names, the
    /// Find box), 8 rows in a square cell: the machine's own glyph when
    /// its cells are 8 rows, else a version cut down to 8 (the CoCo's 32
    /// column characters are 12 rows high). Rows past the 8th are ignored.
    fn panel_glyph(&self, code: u8) -> Glyph {
        self.glyph(code)
    }

    fn glyph_height(&self) -> usize {
        8
    }

    /// The code whose glyph is the one the screen shows for screen code
    /// `s` (ignoring bit 7, which is reverse video), for views of what
    /// bytes written to the screen would look like. Default: `s` itself.
    fn code_for_screen_code(&self, s: u8) -> u8 {
        s & 0x7F
    }

    /// Whether a byte written to the screen shows in reverse video (bit 7
    /// on some machines). Default: when bit 7 is set.
    fn screen_code_reversed(&self, s: u8) -> bool {
        s & 0x80 != 0
    }

    /// The glyph for a code in character set `charset` (not necessarily
    /// the one in use), for previews.
    fn charset_glyph(&self, charset: usize, code: u8) -> Glyph {
        let _ = charset;
        self.glyph(code)
    }

    /// Use a font file for character set `charset` (`None`: the built-in
    /// one). Fails, changing nothing, if the file isn't a font.
    fn load_font(&mut self, charset: usize, file: Option<&[u8]>) -> Result<(), String> {
        let _ = (charset, file);
        Err("this computer's fonts can't be changed".into())
    }

    /// Names of the character sets the machine can display, e.g.
    /// `["Standard", "International"]`. The first is the default.
    fn charsets(&self) -> &'static [&'static str] {
        &["Standard"]
    }

    /// The character set in use (an index into [`Machine::charsets`]).
    fn charset(&self) -> usize {
        0
    }

    /// Switch character set. Affects [`Machine::glyph`] and the clipboard
    /// mapping; the codes in the document never change.
    fn set_charset(&mut self, _index: usize) {}

    /// The code that switches the screen to character set `index`
    /// (typed into the text when the set is switched inside quotes or
    /// with CTRL held), if the machine has one.
    fn charset_code(&self, _index: usize) -> Option<u8> {
        None
    }

    /// Code of the blank (space) character.
    fn space(&self) -> u8;

    /// The colours a character code is always drawn in, as (ink, paper),
    /// if it brings its own (the CoCo's colour graphics blocks). `None`:
    /// the screen's text colour on the screen's background.
    fn cell_colors(&self, _code: u8) -> Option<(Rgb, Rgb)> {
        None
    }

    /// The attribute byte of text that has none, if the machine gives
    /// characters attributes (the CoCo's 40 and 80 columns): background in
    /// bits 0-2, foreground in 3-5, underline in 6, flash in 7. A document's
    /// attribute of 0 means this one.
    fn attr_default(&self) -> Option<u8> {
        None
    }

    /// An attribute in words, for the status bar ("BLK on GRN").
    fn attr_name(&self, _attr: u8) -> String {
        String::new()
    }

    /// How an attribute byte (never 0) draws.
    fn attr_look(&self, _attr: u8) -> Option<AttrLook> {
        None
    }

    /// What the cursor looks like.
    fn cursor_style(&self) -> CursorStyle {
        CursorStyle::Block
    }

    /// The machine's own choices about how the screen looks (the CoCo's
    /// green or orange paper, inverted colours), each cycled by a View
    /// menu item: the item's label for each, in order, as they stand now.
    fn options(&self) -> Vec<String> {
        Vec::new()
    }

    /// Each option's title and the names of its values (the Preferences
    /// page shows them as choices), in the order of [`Machine::options`].
    fn option_choices(&self) -> Vec<(String, Vec<String>)> {
        Vec::new()
    }

    /// Cycle option `n` of [`Machine::options`] to its next value.
    fn cycle_option(&mut self, _n: usize) {}

    /// The current value (a small number) of each option, to be kept in
    /// the settings, and the same put back.
    fn option_values(&self) -> Vec<u8> {
        Vec::new()
    }
    fn set_option_values(&mut self, _values: &[u8]) {}

    /// The screen's text, background and border colours, if the machine
    /// decides them itself (its options say which); they replace the
    /// system's palette.
    fn screen_look(&self) -> Option<[(u8, u8, u8); 3]> {
        None
    }

    /// What `code` does to the text after it, if anything (see
    /// [`crate::attrs`]). Default: nothing.
    fn code_effect(&self, _code: u8) -> Option<CodeEffect> {
        None
    }

    /// The code that has `effect` (the reverse of [`Machine::code_effect`]).
    fn effect_code(&self, _effect: CodeEffect) -> Option<u8> {
        None
    }

    /// Whether `code` is a control code (shown as a symbol, never drawn
    /// reversed by a reverse code).
    fn is_control(&self, _code: u8) -> bool {
        false
    }

    /// The quote character: codes between quotes act only up to the
    /// closing quote and are never hidden (a quote mode).
    fn quote_code(&self) -> Option<u8> {
        None
    }

    /// Whether characters are drawn half as wide as they're tall (an
    /// 80-column screen), all 8 columns of each still shown.
    fn narrow_pixels(&self) -> bool {
        false
    }

    /// Whether characters are drawn twice as wide as they're tall (the
    /// 22-column screen, whose pixels are wide).
    fn wide_pixels(&self) -> bool {
        false
    }

    /// Native screen width in characters (32, 40 or 80 on the CoCo).
    fn screen_columns(&self) -> usize;

    /// Blank columns at the left of the native screen .
    fn left_margin(&self) -> usize;

    /// Machine code used to display an ASCII character in the editor's own
    /// text (status bar, help). Defaults to the ASCII value itself.
    fn ascii_code(&self, c: char) -> u8 {
        if c.is_ascii() { c as u8 } else { b'?' }
    }

    /// Tab stops at start-up. The default is every 8 text columns.
    fn default_tab_stops(&self) -> TabStops {
        let m = self.left_margin();
        TabStops::every(8, m + 8, self.screen_columns(), m, 3)
    }

    /// The Unicode character used for a machine code on the system
    /// clipboard. Default: printable ASCII as itself, anything else as
    /// U+E000 + code (a private-use character).
    fn char_for_code(&self, code: u8) -> char {
        match code {
            0x20..=0x7E => code as char,
            _ => char::from_u32(0xE000 + code as u32).unwrap(),
        }
    }

    /// The machine code for a character pasted from the system clipboard,
    /// or `None` if the machine has no such character. Default: the inverse
    /// of [`Machine::char_for_code`].
    fn code_for_char(&self, c: char) -> Option<u8> {
        match c as u32 {
            0x20..=0x7E => Some(c as u8),
            n @ 0xE000..=0xE0FF => Some((n - 0xE000) as u8),
            _ => None,
        }
    }

    /// A line as UTF-8 for export: each code as [`Machine::char_for_code`],
    /// as on the clipboard.
    fn export_unicode(&self, line: &[u8]) -> String {
        line.iter().map(|&c| self.char_for_code(c)).collect()
    }

    /// A line as standard Unicode for export, readable in any font, and
    /// how many characters had no exact equivalent. Default: printable
    /// ASCII as itself, `?` (counted) for the rest.
    fn export_standard(&self, line: &[u8]) -> (String, usize) {
        let mut lost = 0;
        let s = line
            .iter()
            .map(|&c| match c {
                0x20..=0x7E => c as char,
                _ => {
                    lost += 1;
                    '?'
                }
            })
            .collect();
        (s, lost)
    }

    /// A line as plain ASCII for export. Default: printable ASCII as
    /// itself, other codes as `{$xx}`.
    fn export_ascii(&self, line: &[u8]) -> String {
        line.iter()
            .map(|&c| match c {
                0x20..=0x7E => (c as char).to_string(),
                _ => format!("{{${c:02X}}}"),
            })
            .collect()
    }

    /// Import a PC text file. Default: lines split at LF, CR+LF or CR,
    /// characters as [`Machine::code_for_char`], `?` for the rest.
    fn import_text(&self, bytes: &[u8]) -> Decoded {
        let text = String::from_utf8_lossy(bytes);
        let lines = text
            .lines()
            .map(|l| {
                l.chars()
                    .map(|c| self.code_for_char(c).unwrap_or(b'?'))
                    .collect()
            })
            .collect();
        Decoded {
            lines,
            final_eol: true,
            converted_from: Some("PC text".into()),
            meta: FileMeta::default(),
        }
    }

    /// After Import: whether to offer converting lower case to capitals.
    fn case_offer(&self, _lines: &[Vec<u8>]) -> Option<CaseOffer> {
        None
    }

    /// Whether a file looks like PC text that should be imported rather
    /// than opened.
    fn looks_like_pc_text(&self, _bytes: &[u8]) -> bool {
        false
    }

    /// The file formats the machine reads, most specific first. The last
    /// is the machine's text format: it accepts any file and is used for
    /// new documents (see [`crate::format`]).
    fn formats(&self) -> &'static [&'static dyn FileFormat];

    /// The machine's text format (the last of [`Machine::formats`]).
    fn text_format(&self) -> &'static dyn FileFormat {
        *self
            .formats()
            .last()
            .expect("a machine has at least one format")
    }
}
