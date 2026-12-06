//! Unicode characters and the CoCo's codes: the 32 accented characters
//! bytes $80-$9F show on the 40 and 80 column screens ([`ACCENTED`]) are
//! exact both ways; other letters with accents, and typographic quotes and
//! dashes, map to their nearest ASCII character (one way only: nothing
//! the CoCo has converts back to them).

use crate::font::ACCENTED;

/// Letters, quotes and dashes the CoCo hasn't, and the ASCII character each
/// stands for.
const NEAREST: &[(&str, char)] = &[
    ("ÀÁÂÃĀĂĄ", 'A'),
    ("ãāăąá", 'a'),
    ("ĆĈĊČ", 'C'),
    ("ćĉċč", 'c'),
    ("ÐĎ", 'D'),
    ("ðď", 'd'),
    ("ÈÉÊËĒĔĖĘĚ", 'E'),
    ("ēĕėęě", 'e'),
    ("ĜĞĠĢ", 'G'),
    ("ĝğġģ", 'g'),
    ("Ĥ", 'H'),
    ("ĥ", 'h'),
    ("ÌÍÎÏĨĪĬĮİ", 'I'),
    ("ìíĩīĭįı", 'i'),
    ("Ĵ", 'J'),
    ("ĵ", 'j'),
    ("Ķ", 'K'),
    ("ķ", 'k'),
    ("ĹĻĽĿŁ", 'L'),
    ("ĺļľŀł", 'l'),
    ("ÑŃŅŇ", 'N'),
    ("ñńņň", 'n'),
    ("ÒÕŌŎŐ", 'O'),
    ("òóõōŏő", 'o'),
    ("ŔŖŘ", 'R'),
    ("ŕŗř", 'r'),
    ("ŚŜŞŠ", 'S'),
    ("śŝşš", 's'),
    ("ŢŤ", 'T'),
    ("ţť", 't'),
    ("ÙÚÛŨŪŬŮŰŲ", 'U'),
    ("úũūŭůűų", 'u'),
    ("Ŵ", 'W'),
    ("ŵ", 'w'),
    ("ÝŶŸ", 'Y'),
    ("ýÿŷ", 'y'),
    ("ŹŻŽ", 'Z'),
    ("źżž", 'z'),
    ("\u{2018}\u{2019}\u{201A}\u{2032}", '\''),
    ("\u{201C}\u{201D}\u{201E}", '"'),
    ("\u{2010}\u{2011}\u{2012}\u{2013}\u{2014}\u{2212}", '-'),
    ("\u{00A0}\u{2002}\u{2003}\u{2009}", ' '),
];

/// The byte for a non-ASCII character: the accented character the CoCo
/// has (`$80-$9F`, exact), else the nearest ASCII character, else none.
pub fn code_for_unicode(c: char) -> Option<u8> {
    if let Some(i) = ACCENTED.iter().position(|&a| a == c) {
        return Some(0x80 + i as u8);
    }
    NEAREST
        .iter()
        .find(|(set, _)| set.contains(c))
        .map(|&(_, ascii)| ascii as u8)
}

/// The character for bytes $80-$9F.
pub fn accented(code: u8) -> Option<char> {
    ACCENTED.get(usize::from(code.checked_sub(0x80)?)).copied()
}
