//! CoCo text files: bytes as the CoCo prints them, a carriage return
//! ($0D) ending each line.

use retro_core::{Decoded, Encoded, FileFormat};

/// The carriage return that ends a line.
pub const CR: u8 = 0x0D;
const LF: u8 = 0x0A;

/// Decode a text file, byte for byte.
pub fn decode(bytes: &[u8]) -> Decoded {
    if bytes.is_empty() {
        // One empty line with no CR, so it saves back as an empty file.
        return Decoded {
            lines: vec![Vec::new()],
            final_eol: false,
            converted_from: None,
            meta: Default::default(),
        };
    }
    let final_eol = bytes.last() == Some(&CR);
    let body = if final_eol {
        &bytes[..bytes.len() - 1]
    } else {
        bytes
    };
    Decoded {
        lines: body.split(|&b| b == CR).map(<[u8]>::to_vec).collect(),
        final_eol,
        converted_from: None,
        meta: Default::default(),
    }
}

/// Encode lines with a CR after each (after the last only if `final_eol`).
pub fn encode(lines: &[Vec<u8>], final_eol: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(lines.iter().map(|l| l.len() + 1).sum());
    for (i, l) in lines.iter().enumerate() {
        out.extend_from_slice(l);
        if i + 1 < lines.len() || final_eol {
            out.push(CR);
        }
    }
    out
}

/// Whether a file looks like PC text: it holds line feeds, which CoCo
/// files don't use.
pub fn looks_like_pc_text(bytes: &[u8]) -> bool {
    bytes.contains(&LF)
}

/// CoCo text. Accepts any file, so it goes last in the format list.
pub struct CocoText;

impl FileFormat for CocoText {
    fn name(&self) -> &'static str {
        "CoCo text"
    }

    fn status_name(&self) -> &'static str {
        "TEXT"
    }

    fn extension(&self) -> &'static str {
        "TXT"
    }

    fn shared_extensions(&self) -> &'static [&'static str] {
        &["DAT"]
    }

    fn detect(&self, _bytes: &[u8]) -> bool {
        true
    }

    /// Saved to a disk as an ASCII data file.
    fn disk_file_type(&self) -> &'static str {
        "TXT"
    }

    fn decode(&self, bytes: &[u8]) -> Result<Decoded, String> {
        Ok(decode(bytes))
    }

    fn can_encode(&self) -> bool {
        true
    }

    fn encode(&self, doc: &retro_core::Document) -> Result<Encoded, String> {
        Ok(Encoded::clean(encode(doc.lines(), doc.final_eol)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_files() {
        for bytes in [
            &b"10 PRINT \"HI\"\r20 GOTO 10\r"[..],
            &b"NO FINAL CR\rLAST"[..],
            &b"\r\r"[..],
            &b"\x00\x93\xff\r"[..],
            &b""[..],
        ] {
            let d = decode(bytes);
            assert_eq!(encode(&d.lines, d.final_eol), bytes, "{bytes:?}");
        }
    }

    #[test]
    fn splits_lines() {
        let d = decode(b"A\rBC\r");
        assert_eq!(d.lines, vec![b"A".to_vec(), b"BC".to_vec()]);
        assert!(d.final_eol);
        assert!(looks_like_pc_text(b"A\nB"));
        assert!(!looks_like_pc_text(b"A\rB"));
    }
}
