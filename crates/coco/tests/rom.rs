//! Programs typed into the real Disk BASIC 1.1 in XRoar and SAVEd (the
//! files in `fixtures`) must read back and write out byte for byte.

use coco::basic::{DISK_BASIC, decode, encode, parse};

fn check(name: &str, bytes: &[u8]) {
    let p = parse(bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
    let d = decode(&DISK_BASIC, bytes).unwrap();
    let again = encode(&DISK_BASIC, &d.lines, p.start);
    assert!(again.warning.is_none(), "{name}: {:?}", again.warning);
    assert_eq!(
        again.bytes,
        &bytes[..3 + p.len],
        "{name}: LIST text {:?}",
        d.lines
            .iter()
            .map(|l| String::from_utf8_lossy(l).into_owned())
            .collect::<Vec<_>>()
    );
}

#[test]
fn programs_saved_by_the_rom_round_trip() {
    check("rom1", include_bytes!("fixtures/rom1.bas"));
    check("rom2", include_bytes!("fixtures/rom2.bas"));
    check("rom3", include_bytes!("fixtures/rom3.bas"));
}

#[test]
fn typed_lines_crunch_as_the_rom_does() {
    // rom2.src is what was typed (lines ending \r); the result must be
    // what the ROM stored.
    let src = include_str!("fixtures/rom2.src");
    let typed: Vec<Vec<u8>> = src
        .split("\\r")
        .filter(|l| l.starts_with(|c: char| c.is_ascii_digit()))
        .map(|l| l.as_bytes().to_vec())
        .collect();
    let rom = include_bytes!("fixtures/rom2.bas");
    let p = parse(rom).unwrap();
    let e = encode(&DISK_BASIC, &typed, p.start);
    assert_eq!(e.bytes, &rom[..3 + p.len]);
}
