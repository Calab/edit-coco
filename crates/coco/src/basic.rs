//! Color BASIC, Extended Color BASIC and Disk BASIC programs (the files
//! Disk BASIC's SAVE writes), read into LIST text and written back as
//! typing the lines in on the machine would store them.
//!
//! File layout: `$FF`, the program's length (2 bytes, big-endian), then
//! the program as it is in memory: each line is the address of the next
//! line (2 bytes), the line number (2), the text with keywords as tokens,
//! and `$00`; two zero bytes end the program. All numbers are big-endian.
//!
//! Tokens, from the ROMs (Color BASIC 1.3, Extended BASIC 1.1, Disk BASIC
//! 1.1): commands are `$80` upwards, in three tables (Color BASIC `$80`-
//! `$B4`, Extended `$B5`-`$CD`, Disk `$CE`-`$E1`); functions are `$FF`
//! and then a code (`$80`-`$93`, `$94`-`$A1`, `$A2`-`$A7`).
//!
//! The crunching rules were checked against the real ROMs run in XRoar
//! (the files in `tests/fixtures`): keywords are found anywhere outside
//! strings, as typed; spaces are kept, except those after the line
//! number; `?` is PRINT; after REM and `'` the rest of the line is left
//! alone; DATA is left alone up to a colon outside quotes; ELSE and `'`
//! are stored after a colon of their own (LIST doesn't show it).

use retro_core::{Decoded, Document, Encoded, FileFormat, FileMeta, Memory};

const COLOR_COMMANDS: [&str; 53] = [
    "FOR", "GO", "REM", "'", "ELSE", "IF", "DATA", "PRINT", "ON", "INPUT", "END", "NEXT", "DIM",
    "READ", "RUN", "RESTORE", "RETURN", "STOP", "POKE", "CONT", "LIST", "CLEAR", "NEW", "CLOAD",
    "CSAVE", "OPEN", "CLOSE", "LLIST", "SET", "RESET", "CLS", "MOTOR", "SOUND", "AUDIO", "EXEC",
    "SKIPF", "TAB(", "TO", "SUB", "THEN", "NOT", "STEP", "OFF", "+", "-", "*", "/", "^", "AND",
    "OR", ">", "=", "<",
];
const COLOR_FUNCTIONS: [&str; 20] = [
    "SGN", "INT", "ABS", "USR", "RND", "SIN", "PEEK", "LEN", "STR$", "VAL", "ASC", "CHR$", "EOF",
    "JOYSTK", "LEFT$", "RIGHT$", "MID$", "POINT", "INKEY$", "MEM",
];
const EXTENDED_COMMANDS: [&str; 25] = [
    "DEL", "EDIT", "TRON", "TROFF", "DEF", "LET", "LINE", "PCLS", "PSET", "PRESET", "SCREEN",
    "PCLEAR", "COLOR", "CIRCLE", "PAINT", "GET", "PUT", "DRAW", "PCOPY", "PMODE", "PLAY", "DLOAD",
    "RENUM", "FN", "USING",
];
const EXTENDED_FUNCTIONS: [&str; 14] = [
    "ATN", "COS", "TAN", "EXP", "FIX", "LOG", "POS", "SQR", "HEX$", "VARPTR", "INSTR", "TIMER",
    "PPOINT", "STRING$",
];
const DISK_COMMANDS: [&str; 20] = [
    "DIR", "DRIVE", "FIELD", "FILES", "KILL", "LOAD", "LSET", "MERGE", "RENAME", "RSET", "SAVE",
    "WRITE", "VERIFY", "UNLOAD", "DSKINI", "BACKUP", "COPY", "DSKI$", "DSKO$", "DOS",
];
const DISK_FUNCTIONS: [&str; 6] = ["CVN", "FREE", "LOC", "LOF", "MKN$", "AS"];

/// The token that starts a function: its code follows.
const FUNCTION_PREFIX: u8 = 0xFF;
const REM: u8 = 0x82;
const APOSTROPHE: u8 = 0x83;
const ELSE: u8 = 0x84;
const DATA: u8 = 0x86;
const PRINT: u8 = 0x87;

/// A BASIC version: its keywords, from token `$80`.
pub struct Dialect {
    pub name: &'static str,
    pub status: &'static str,
    /// Extended BASIC's keywords too.
    pub extended: bool,
    /// Disk BASIC's keywords too (it includes Extended's).
    pub disk: bool,
}

pub static COLOR_BASIC: Dialect = Dialect {
    name: "Color BASIC",
    status: "COLOR",
    extended: false,
    disk: false,
};
pub static EXTENDED_BASIC: Dialect = Dialect {
    name: "Extended BASIC",
    status: "EXTENDED",
    extended: true,
    disk: false,
};
pub static DISK_BASIC: Dialect = Dialect {
    name: "Disk BASIC",
    status: "DISK",
    extended: true,
    disk: true,
};

/// Where a program starts in memory with Color BASIC alone, and with
/// Extended (or Disk) BASIC, whose graphics pages come first.
pub const COLOR_START: u16 = 0x0601;
pub const EXTENDED_START: u16 = 0x2601;

pub static COLOR_MEMORY: [Memory; 1] = [Memory {
    name: "Color BASIC",
    load_address: COLOR_START,
    bytes_free: 26_000,
}];
pub static EXTENDED_MEMORY: [Memory; 1] = [Memory {
    name: "Extended BASIC",
    load_address: EXTENDED_START,
    bytes_free: 22_000,
}];

impl Dialect {
    /// The command words, with their tokens, in the order the machine
    /// looks them up.
    fn commands(&self) -> impl Iterator<Item = (u8, &'static str)> {
        let tables: [(&'static [&'static str], u8, bool); 3] = [
            (&COLOR_COMMANDS, 0x80, true),
            (&EXTENDED_COMMANDS, 0xB5, self.extended),
            (&DISK_COMMANDS, 0xCE, self.disk),
        ];
        tables
            .into_iter()
            .filter(|t| t.2)
            .flat_map(|(words, first, _)| {
                words
                    .iter()
                    .enumerate()
                    .map(move |(i, &w)| (first + i as u8, w))
            })
    }

    /// The function words, with their codes (after `$FF`).
    fn functions(&self) -> impl Iterator<Item = (u8, &'static str)> {
        let tables: [(&'static [&'static str], u8, bool); 3] = [
            (&COLOR_FUNCTIONS, 0x80, true),
            (&EXTENDED_FUNCTIONS, 0x94, self.extended),
            (&DISK_FUNCTIONS, 0xA2, self.disk),
        ];
        tables
            .into_iter()
            .filter(|t| t.2)
            .flat_map(|(words, first, _)| {
                words
                    .iter()
                    .enumerate()
                    .map(move |(i, &w)| (first + i as u8, w))
            })
    }

    fn command(&self, token: u8) -> Option<&'static str> {
        self.commands().find(|&(t, _)| t == token).map(|(_, w)| w)
    }

    fn function(&self, code: u8) -> Option<&'static str> {
        self.functions().find(|&(c, _)| c == code).map(|(_, w)| w)
    }
}

/// A program read from a file.
#[derive(Debug, PartialEq, Eq)]
pub struct Program {
    /// Where it starts in memory (worked out from the line addresses).
    pub start: u16,
    /// Each line's number and tokenized text.
    pub lines: Vec<(u16, Vec<u8>)>,
    /// The program's length in the file.
    pub len: usize,
}

fn be(b: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([b[i], b[i + 1]])
}

/// Read a tokenized program file.
pub fn parse(bytes: &[u8]) -> Result<Program, String> {
    if bytes.len() < 5 || bytes[0] != 0xFF {
        return Err("not a BASIC program (no $FF header)".into());
    }
    let len = usize::from(be(bytes, 1));
    let Some(body) = bytes.get(3..3 + len) else {
        return Err("the program is shorter than its header says".into());
    };
    let mut lines = Vec::new();
    let mut start = None;
    let mut i = 0;
    loop {
        if i + 2 > body.len() {
            return Err("the program has no end".into());
        }
        let link = be(body, i);
        if link == 0 {
            break;
        }
        if i + 5 > body.len() {
            return Err("a line is cut short".into());
        }
        let number = be(body, i + 2);
        let Some(end) = body[i + 4..].iter().position(|&b| b == 0) else {
            return Err("a line has no end".into());
        };
        let text = body[i + 4..i + 4 + end].to_vec();
        // The link is the address of the next line: the lines' own sizes
        // say where the program starts.
        let next = i + 4 + end + 1;
        let begins = usize::from(link).checked_sub(next);
        match (start, begins) {
            (None, Some(s)) if s <= usize::from(u16::MAX) => start = Some(s),
            (Some(s), Some(t)) if s == t => {}
            _ => return Err("the line addresses don't fit together".into()),
        }
        lines.push((number, text));
        i = next;
    }
    Ok(Program {
        start: start.map_or(EXTENDED_START, |s| s as u16),
        lines,
        len,
    })
}

/// One piece of a tokenized line.
enum Piece<'a> {
    /// Text as it stands (strings, REM, DATA, plain characters).
    Raw(&'a [u8]),
    Command(u8),
    Function(u8),
}

/// A line's pieces, as LIST reads it: tokens outside strings are words,
/// the rest of a REM or `'` is left alone, and so is DATA up to a colon
/// outside quotes. The colon stored before ELSE and `'` is dropped.
fn pieces(text: &[u8]) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < text.len() {
        let b = text[i];
        match b {
            b'"' => {
                let end = text[i + 1..]
                    .iter()
                    .position(|&c| c == b'"')
                    .map_or(text.len(), |p| i + 2 + p);
                out.push(Piece::Raw(&text[i..end]));
                i = end;
            }
            b':' if matches!(text.get(i + 1), Some(&ELSE | &APOSTROPHE)) => i += 1,
            FUNCTION_PREFIX if i + 1 < text.len() => {
                out.push(Piece::Function(text[i + 1]));
                i += 2;
            }
            REM | APOSTROPHE => {
                out.push(Piece::Command(b));
                out.push(Piece::Raw(&text[i + 1..]));
                i = text.len();
            }
            DATA => {
                out.push(Piece::Command(b));
                let mut end = i + 1;
                let mut quoted = false;
                while end < text.len() && (quoted || text[end] != b':') {
                    quoted ^= text[end] == b'"';
                    end += 1;
                }
                out.push(Piece::Raw(&text[i + 1..end]));
                i = end;
            }
            0x80.. => {
                out.push(Piece::Command(b));
                i += 1;
            }
            _ => {
                let end = text[i..]
                    .iter()
                    .position(|&c| c >= 0x80 || c == b'"' || c == b':')
                    .map_or(text.len(), |p| (i + p).max(i + 1));
                out.push(Piece::Raw(&text[i..end]));
                i = end;
            }
        }
    }
    out
}

/// A line's text as LIST shows it.
pub fn list(d: &Dialect, text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for piece in pieces(text) {
        match piece {
            Piece::Raw(r) => out.extend_from_slice(r),
            Piece::Command(t) => out.extend_from_slice(d.command(t).unwrap_or("?").as_bytes()),
            Piece::Function(c) => out.extend_from_slice(d.function(c).unwrap_or("?").as_bytes()),
        }
    }
    out
}

/// The keyword at the start of `input`: a command token, or a function's
/// code, and how many characters it takes.
fn find_keyword(d: &Dialect, input: &[u8]) -> Option<(Option<u8>, u8, usize)> {
    if let Some((t, w)) = d.commands().find(|(_, w)| input.starts_with(w.as_bytes())) {
        return Some((None, t, w.len()));
    }
    d.functions()
        .find(|(_, w)| input.starts_with(w.as_bytes()))
        .map(|(c, w)| (Some(FUNCTION_PREFIX), c, w.len()))
}

/// Tokenize a line's text as typing it in would: keywords become tokens
/// (found anywhere outside strings, REM, `'` and DATA), `?` is PRINT.
pub fn crunch(d: &Dialect, text: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let c = text[i];
        if c == b'"' {
            let end = text[i + 1..]
                .iter()
                .position(|&q| q == b'"')
                .map_or(text.len(), |p| i + 2 + p);
            out.extend_from_slice(&text[i..end]);
            i = end;
        } else if let Some((prefix, token, len)) = find_keyword(d, &text[i..]) {
            i += len;
            match (prefix, token) {
                (None, ELSE) => out.extend_from_slice(&[b':', ELSE]),
                (None, APOSTROPHE) => {
                    out.extend_from_slice(&[b':', APOSTROPHE]);
                    out.extend_from_slice(&text[i..]);
                    i = text.len();
                }
                (None, REM) => {
                    out.push(REM);
                    out.extend_from_slice(&text[i..]);
                    i = text.len();
                }
                (None, DATA) => {
                    out.push(DATA);
                    let mut quoted = false;
                    while i < text.len() && (quoted || text[i] != b':') {
                        quoted ^= text[i] == b'"';
                        out.push(text[i]);
                        i += 1;
                    }
                }
                (None, t) => out.push(t),
                (Some(p), code) => out.extend_from_slice(&[p, code]),
            }
        } else if c == b'?' {
            out.push(PRINT);
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// The line number at the start of a line (leading spaces allowed), and
/// where the text after it starts, past any spaces.
fn line_number(line: &[u8]) -> Option<(u32, usize)> {
    let digits_from = line.iter().position(|&b| b != b' ')?;
    let digits = line[digits_from..]
        .iter()
        .take_while(|b| b.is_ascii_digit())
        .count();
    if digits == 0 {
        return None;
    }
    let n = line[digits_from..digits_from + digits]
        .iter()
        .fold(0u32, |n, &d| {
            n.saturating_mul(10).saturating_add(u32::from(d - b'0'))
        });
    let start = digits_from + digits;
    let skip = line[start..].iter().take_while(|&&b| b == b' ').count();
    Some((n, start + skip))
}

/// The highest line number BASIC takes.
pub const MAX_LINE: u32 = 63999;

/// Read a program file into LIST text, one line each.
pub fn decode(d: &Dialect, bytes: &[u8]) -> Result<Decoded, String> {
    let p = parse(bytes)?;
    let mut lines: Vec<Vec<u8>> = p
        .lines
        .iter()
        .map(|(n, text)| {
            let mut l = format!("{n} ").into_bytes();
            l.extend(list(d, text));
            l
        })
        .collect();
    if lines.is_empty() {
        lines.push(Vec::new());
    }
    Ok(Decoded {
        lines,
        final_eol: true,
        converted_from: None,
        meta: FileMeta {
            load_address: Some(p.start),
            trailer: Vec::new(),
            program_len: p.len,
            ..FileMeta::default()
        },
    })
}

/// Write lines of LIST text as a program file starting at `start`.
pub fn encode(d: &Dialect, lines: &[Vec<u8>], start: u16) -> Encoded {
    let mut program: std::collections::BTreeMap<u32, Vec<u8>> = Default::default();
    let mut no_number = Vec::new();
    let mut too_big = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.iter().all(|&b| b == b' ') {
            continue;
        }
        let Some((number, from)) = line_number(line) else {
            no_number.push(index + 1);
            continue;
        };
        if number > MAX_LINE {
            too_big.push(index + 1);
            continue;
        }
        // A number alone deletes the line.
        if from >= line.len() {
            program.remove(&number);
            continue;
        }
        program.insert(number, crunch(d, &line[from..]));
    }
    let mut body = Vec::new();
    let mut addr = usize::from(start);
    for (number, text) in &program {
        addr += 4 + text.len() + 1;
        body.extend_from_slice(&(addr as u16).to_be_bytes());
        body.extend_from_slice(&(*number as u16).to_be_bytes());
        body.extend_from_slice(text);
        body.push(0);
    }
    body.extend_from_slice(&[0, 0]);
    let mut out = vec![0xFF];
    out.extend_from_slice(&(body.len() as u16).to_be_bytes());
    out.extend(body);

    let list_lines = |v: &[usize]| {
        let shown: Vec<String> = v.iter().take(8).map(|n| n.to_string()).collect();
        let more = if v.len() > 8 { ", ..." } else { "" };
        format!("{}{more}", shown.join(", "))
    };
    let mut items = Vec::new();
    if !no_number.is_empty() {
        items.push(format!(
            "Missing line numbers on lines {} (BASIC can't store them: left out)",
            list_lines(&no_number)
        ));
    }
    if !too_big.is_empty() {
        items.push(format!(
            "Line numbers over {MAX_LINE} on lines {} (left out)",
            list_lines(&too_big)
        ));
    }
    let warning = (!items.is_empty()).then(|| {
        let bullets: Vec<String> = items.iter().map(|i| format!("- {i}")).collect();
        format!("This file contains:\n{}", bullets.join("\n"))
    });
    Encoded {
        bytes: out,
        warning,
    }
}

/// Tokens in `bytes`' program that `d` doesn't know.
fn unknown_tokens(d: &Dialect, p: &Program) -> usize {
    p.lines
        .iter()
        .flat_map(|(_, t)| pieces(t))
        .filter(|piece| match piece {
            Piece::Command(t) => d.command(*t).is_none(),
            Piece::Function(c) => d.function(*c).is_none(),
            Piece::Raw(_) => false,
        })
        .count()
}

/// A tokenized BASIC program in dialect `dialect`, as SAVE writes it.
pub struct CocoBasic {
    pub dialect: &'static Dialect,
    pub memory: &'static [Memory],
}

impl FileFormat for CocoBasic {
    fn name(&self) -> &'static str {
        self.dialect.name
    }

    fn status_name(&self) -> &'static str {
        self.dialect.status
    }

    fn extension(&self) -> &'static str {
        "BAS"
    }

    fn shared_extensions(&self) -> &'static [&'static str] {
        &["BAS"]
    }

    fn detect(&self, bytes: &[u8]) -> bool {
        self.misfit(bytes).is_some()
    }

    /// Tokens the dialect doesn't know.
    fn misfit(&self, bytes: &[u8]) -> Option<usize> {
        let p = parse(bytes).ok()?;
        Some(unknown_tokens(self.dialect, &p))
    }

    fn looks_like(&self, bytes: &[u8]) -> bool {
        bytes.len() >= 5 && bytes[0] == 0xFF
    }

    fn decode(&self, bytes: &[u8]) -> Result<Decoded, String> {
        decode(self.dialect, bytes)
    }

    fn memory(&self) -> &'static [Memory] {
        self.memory
    }

    fn disk_file_type(&self) -> &'static str {
        "BAS"
    }

    fn supports_attributes(&self) -> bool {
        false
    }

    fn can_encode(&self) -> bool {
        true
    }

    fn encode(&self, doc: &Document) -> Result<Encoded, String> {
        let start = doc.meta.load_address.unwrap_or(self.memory[0].load_address);
        Ok(encode(self.dialect, doc.lines(), start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crunched(s: &[u8]) -> Vec<u8> {
        crunch(&DISK_BASIC, s)
    }

    #[test]
    fn keywords_become_tokens() {
        assert_eq!(crunched(b"PRINT\"HI\""), b"\x87\"HI\"");
        assert_eq!(crunched(b"?A"), b"\x87A");
        assert_eq!(crunched(b"FORI=1TO5"), b"\x80I\xb31\xa55");
        // GOTO is GO and TO; GOSUB is GO and SUB.
        assert_eq!(crunched(b"GOTO 10"), b"\x81\xa5 10");
        assert_eq!(crunched(b"GOSUB 10"), b"\x81\xa6 10");
        // Functions are $FF and a code, Extended's and Disk's too.
        assert_eq!(crunched(b"CHR$(65)"), b"\xff\x8b(65)");
        assert_eq!(crunched(b"SQR(1)"), b"\xff\x9b(1)");
        assert_eq!(crunched(b"AS"), b"\xff\xa7");
        assert_eq!(crunched(b"DSKI$"), b"\xdf");
        // Without Extended BASIC they are letters.
        assert_eq!(crunch(&COLOR_BASIC, b"SQR"), b"SQR");
    }

    #[test]
    fn else_and_apostrophe_come_with_a_colon() {
        assert_eq!(crunched(b"A ELSE B"), b"A :\x84 B");
        assert_eq!(crunched(b"A:ELSE B"), b"A::\x84 B");
        assert_eq!(crunched(b"'HI TO"), b":\x83HI TO");
        assert_eq!(list(&DISK_BASIC, b"A :\x84 B"), b"A ELSE B");
        assert_eq!(list(&DISK_BASIC, b"A::\x84 B"), b"A:ELSE B");
    }

    #[test]
    fn strings_rem_and_data_stay_as_typed() {
        assert_eq!(crunched(b"PRINT\"TO\""), b"\x87\"TO\"");
        assert_eq!(crunched(b"REM TO ?"), b"\x82 TO ?");
        assert_eq!(crunched(b"DATA TO,\"A:B\":TO"), b"\x86 TO,\"A:B\":\xa5");
        assert_eq!(crunched(b"DATA ?"), b"\x86 ?");
        // Graphics blocks in a string aren't tokens.
        assert_eq!(list(&DISK_BASIC, b"\x87\"\xa5\xff\""), b"PRINT\"\xa5\xff\"");
    }

    #[test]
    fn line_numbers() {
        assert_eq!(line_number(b"10 PRINT"), Some((10, 3)));
        assert_eq!(line_number(b"10   PRINT"), Some((10, 5)));
        assert_eq!(line_number(b"PRINT"), None);
        assert_eq!(line_number(b"  20"), Some((20, 4)));
    }

    #[test]
    fn encodes_a_small_program() {
        let lines = vec![b"20 GOTO 10".to_vec(), b"10 PRINT \"A\"".to_vec()];
        let e = encode(&EXTENDED_BASIC, &lines, EXTENDED_START);
        assert!(e.warning.is_none());
        let want: &[u8] =
            b"\xff\x00\x16\x26\x0b\x00\x0a\x87 \"A\"\x00\x26\x15\x00\x14\x81\xa5 10\x00\x00\x00";
        assert_eq!(e.bytes, want);
        // Read back.
        let d = decode(&EXTENDED_BASIC, &e.bytes).unwrap();
        assert_eq!(
            d.lines,
            vec![b"10 PRINT \"A\"".to_vec(), b"20 GOTO 10".to_vec()]
        );
        assert_eq!(d.meta.load_address, Some(EXTENDED_START));
    }

    #[test]
    fn missing_numbers_and_deletions() {
        let lines = vec![
            b"10 A=1".to_vec(),
            b"PRINT".to_vec(),
            b"10".to_vec(),
            b"70000 A".to_vec(),
        ];
        let e = encode(&COLOR_BASIC, &lines, COLOR_START);
        let w = e.warning.unwrap();
        assert!(w.contains("lines 2") && w.contains("lines 4"), "{w}");
        // Line 10 was deleted by the number alone.
        assert_eq!(e.bytes, b"\xff\x00\x02\x00\x00");
    }

    #[test]
    fn dialects_are_told_apart() {
        let c = encode(&COLOR_BASIC, &[b"10 PRINT 1".to_vec()], COLOR_START).bytes;
        let x = encode(&EXTENDED_BASIC, &[b"10 A=SQR(2)".to_vec()], EXTENDED_START).bytes;
        let f = [&COLOR_MEMORY[..], &EXTENDED_MEMORY[..]];
        let _ = f;
        let color = CocoBasic {
            dialect: &COLOR_BASIC,
            memory: &COLOR_MEMORY,
        };
        let ext = CocoBasic {
            dialect: &EXTENDED_BASIC,
            memory: &EXTENDED_MEMORY,
        };
        assert_eq!(color.misfit(&c), Some(0));
        assert_eq!(color.misfit(&x), Some(1));
        assert_eq!(ext.misfit(&x), Some(0));
        assert_eq!(parse(&c).unwrap().start, COLOR_START);
        assert_eq!(parse(&x).unwrap().start, EXTENDED_START);
        assert!(parse(b"hello world").is_err());
    }
}
