//! Edit CoCo: a text and BASIC editor for Commodore computer files.
//!
//! Usage: edit-coco [FILE]

// Don't open a console window alongside the editor on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod disk;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use coco::{Cbm, Model, keyboard::CbmKeyboard, model};
use retro_sdl::{
    AppSpec, System,
    render::{ColorModel, Palette},
};

/// The Open and Save dialogs' file types, one per language.
const OPEN_FILTERS: &[(&str, &[&str])] = &[
    ("BASIC programs", &["PRG"]),
    ("PETSCII text", &["SEQ", "TXT"]),
];

/// Help > File Types: the extensions for each language.
const FILE_TYPES: &[&str] = &[
    "FILE TYPES",
    "",
    ".PRG  BASIC programs, tokenized as the machine",
    "      SAVEs them: BASIC 2.0 (C64, VIC-20, PET),",
    "      BASIC 4.0 and 1.0 (PET), BASIC 7.0 (C128)",
    "      and Simons' BASIC (C64)",
    ".SEQ  PETSCII text: a carriage return ($0D)",
    "      ends each line",
    ".TXT  The same",
    "",
    "Opening reads a program as LIST shows it, and",
    "switches the window to the machine it's for: a",
    "program loading at $0801 is the C64's, $1001 or",
    "$1201 the VIC-20's, $0401 the PET's (or the",
    "VIC-20's with 3K more, if the window shows the",
    "VIC-20), $1C01 the C128's. BASIC 4.0's disk",
    "commands mean a PET; Simons' BASIC is recognised",
    "by its own keywords.",
    "Anything else opens as PETSCII text.",
    "",
    "Saving a program stores each line exactly as",
    "typing it in on the machine would: keywords",
    "become tokens outside quotes, REM and DATA; ? is",
    "PRINT; abbreviations work (g+Shift+O is GOTO);",
    "lines are sorted by number, and a number alone",
    "deletes its line. Save warns first about lines",
    "it can't store (no line number) and characters",
    "BASIC drops (graphics outside quotes).",
    "",
    "Bytes after a program (machine code started by",
    "SYS) are kept and saved after it again; opening",
    "offers to strip them off.",
    "",
    "DISK IMAGES",
    "",
    ".D64  1541 disks (35 or 40 tracks)",
    ".D71  1571 disks",
    ".D81  1581 disks, with directories (partitions)",
    "",
    "File > Open from Image and Save to Image read and",
    "write the files on CBM DOS disks. A file opened",
    "from an image stays linked to it: Save (Ctrl+S)",
    "writes it back, keeping its file type.",
    "",
    "Opening: a PRG file is read by its contents (a",
    "BASIC program, or text); SEQ, USR and REL files",
    "as PETSCII text.",
    "",
    "Saving: choose PRG, SEQ or USR beside the name",
    "(BASIC programs start as PRG, text as SEQ). Names",
    "are up to 16 characters. Locked files (PRG<) can't",
    "be replaced. On a 1581 disk, Create Directory",
    "makes a partition of 3 tracks or more.",
    "",
    "Rename (F2) and Delete (Delete key) change the",
    "selected file or directory. Delete asks first",
    "and can't be undone; a directory must be empty.",
    "Locked files (PRG<) are refused.",
    "",
    "New Image makes a blank 1541, 1571 or 1581 disk",
    "with a disk name and two-character ID, as the",
    "drive's N0:NAME,ID does. Choose Folder... and the",
    "File name box say where the image is saved; an",
    "existing file is never overwritten.",
    "",
    "Keep backups of your disk images: saving changes",
    "the image file itself. You are responsible for",
    "your own files and data.",
    "",
    "An image file that's read-only on the PC is",
    "treated as write-protected and never changed.",
    "Don't save to an image mounted in an emulator: it",
    "keeps its own copy and can write it back over the",
    "editor's changes.",
    "",
    "EXPORT AND IMPORT",
    "",
    "File > Export writes PC text, in one of three forms:",
    "",
    "Unicode   UTF-8, every character exact: ASCII and",
    "          \u{a3} and the arrows as themselves, the rest in the",
    "          Private Use Area (U+E000 + code), as on the",
    "          clipboard.",
    "Standard  UTF-8 for any font; graphics and control",
    "          codes become ? (Export warns first).",
    "ASCII     Plain ASCII; other codes as tags, e.g.",
    "          {$93} for CLR.",
    "",
    "File > Import reads a PC text file as PETSCII:",
    "Unicode and ASCII exports come back exactly;",
    "characters with no Commodore equivalent become ?.",
];

const C64_HELP: &[&str] = &[
    "C64 KEYS",
    "",
    "CTRL is right Ctrl and C= is right Alt (or AltGr:",
    "Edit > Preferences). Left Alt opens the menus.",
    "",
    "a-z             Letters ($41-$5A)",
    "Shift+letter    Graphics, or capitals in Mixed",
    "                case ($C1-$DA)",
    "`               Left arrow ($5F)",
    "^               Up arrow ($5E)",
    "\\               \u{a3} (pound)",
    "~               \u{3c0} (pi)",
    "| and _         Shift+\u{a3} and Shift+- graphics",
    "",
    "CTRL+1 to 8     Colours: BLK WHT RED CYN PUR",
    "                GRN BLU YEL",
    "CTRL+9          RVS ON",
    "CTRL+0          RVS OFF",
    "CTRL+letter     Control codes $01-$1A (CTRL+N",
    "                switches to Mixed case);",
    "                CTRL+M is RETURN",
    "C=+1 to 8       Colours: ORN BRN LRD GR1 GR2",
    "                LGR LBL GR3",
    "C=+letter       The graphic on the key's left",
    "C=+-            The graphic on -",
    "C=+Shift+= 2 8  The graphics on + @ * (the",
    "                PC keys showing them)",
    "C=+Space or CTRL+Space   Shift+Space ($A0)",
    "Shift+CTRL+2 8 =  Shift+@ * + graphics ($BA $C0",
    "                $DB: the PC's shifted keys type @ * +)",
    "",
    "CTRL with an editing key inserts its code",
    "instead of acting:",
    "CTRL+arrows     {UP} {DOWN} {LEFT} {RIGHT}",
    "CTRL+Home       {HOME}; with Shift, {CLR}",
    "CTRL+Insert     {INST}",
    "CTRL+Delete     {DEL}",
    "CTRL+Enter      Shift+RETURN",
    "CTRL+Esc        RUN/STOP; with Shift, Shift+",
    "                RUN/STOP",
    "CTRL+F1 to F8   {F1} to {F8}",
    "",
    "Control codes show as reversed characters, as",
    "in a listing on the C64.",
    "",
    "Keys with no C64 equivalent ({ }) are ignored.",
    "",
    "Shift+C= (or F7) switches between the Graphics",
    "and Mixed case character sets. In quotes, or with",
    "CTRL held too, it also types the code that",
    "switches: {$0E} to Mixed case (CTRL+N types it",
    "too), {$8E} to Graphics.",
];

/// The C128: the C64's keys, and its own extras.
const C128_HELP: &[&str] = &[
    "C128 EXTRA KEYS",
    "",
    "Esc             ESC ($1B), which starts the",
    "                C128's escape sequences",
    "F12             HELP ($84)",
    "Tab             Next tab stop, as the C128's TAB",
    "CTRL+Tab        The TAB code ($09); with Shift,",
    "                set/clear tab ($18)",
    "CTRL+J          LINE FEED ($0A)",
    "",
    "On the 80-column screen (System > C128 80) each",
    "character has its own attributes. These codes act",
    "on the text after them, as colours do:",
    "CTRL+B          Underline on ($02)",
    "CTRL+O          Flash on ($0F)",
    "CTRL+N          Mixed case for what follows ($0E)",
    "                (Shift+C= with CTRL types it too)",
    "{$82} {$8F} {$8E}  Underline off, flash off,",
    "                Graphics (paste, or Shift+C=",
    "                with CTRL for {$8E})",
    "",
    "C128 KEYS",
    "",
    "CTRL is right Ctrl and C= is right Alt (or AltGr:",
    "Edit > Preferences). Left Alt opens the menus.",
    "",
    "a-z             Letters ($41-$5A)",
    "Shift+letter    Graphics, or capitals in Mixed",
    "                case ($C1-$DA)",
    "`               Left arrow ($5F)",
    "^               Up arrow ($5E)",
    "\\               \u{a3} (pound)",
    "~               \u{3c0} (pi)",
    "| and _         Shift+\u{a3} and Shift+- graphics",
    "",
    "CTRL+1 to 8     Colours: BLK WHT RED CYN PUR",
    "                GRN BLU YEL",
    "CTRL+9          RVS ON",
    "CTRL+0          RVS OFF",
    "CTRL+letter     Control codes $01-$1A (CTRL+N",
    "                switches to Mixed case);",
    "                CTRL+M is RETURN",
    "C=+1 to 8       Colours: ORN BRN LRD GR1 GR2",
    "                LGR LBL GR3",
    "C=+letter       The graphic on the key's left",
    "C=+-            The graphic on -",
    "C=+Shift+= 2 8  The graphics on + @ * (the",
    "                PC keys showing them)",
    "C=+Space or CTRL+Space   Shift+Space ($A0)",
    "Shift+CTRL+2 8 =  Shift+@ * + graphics ($BA $C0",
    "                $DB: the PC's shifted keys type @ * +)",
    "",
    "CTRL with an editing key inserts its code",
    "instead of acting:",
    "CTRL+arrows     {UP} {DOWN} {LEFT} {RIGHT}",
    "CTRL+Home       {HOME}; with Shift, {CLR}",
    "CTRL+Insert     {INST}",
    "CTRL+Delete     {DEL}",
    "CTRL+Enter      Shift+RETURN",
    "CTRL+Esc        RUN/STOP; with Shift, Shift+",
    "                RUN/STOP",
    "CTRL+F1 to F8   {F1} to {F8}",
    "",
    "Control codes show as reversed characters, as",
    "in a listing on the C64.",
    "",
    "Keys with no C64 equivalent ({ }) are ignored.",
    "",
    "Shift+C= (or F7) switches between the Graphics",
    "and Mixed case character sets. In quotes, or with",
    "CTRL held too, it also types the code that",
    "switches: {$0E} to Mixed case (CTRL+N types it",
    "too), {$8E} to Graphics.",
];

/// The VIC-20's keys: as the C64's, except CTRL and C=+digits.
const VIC20_HELP: &[&str] = &[
    "VIC-20 KEYS",
    "",
    "CTRL is right Ctrl and C= is right Alt (or AltGr:",
    "Edit > Preferences). Left Alt opens the menus.",
    "",
    "a-z             Letters ($41-$5A)",
    "Shift+letter    Graphics, or capitals in Mixed",
    "                case ($C1-$DA)",
    "`               Left arrow ($5F)",
    "^               Up arrow ($5E)",
    "\\               \u{a3} (pound)",
    "~               \u{3c0} (pi)",
    "| and _         Shift+\u{a3} and Shift+- graphics",
    "",
    "CTRL+1 to 8     Colours: BLK WHT RED CYN PUR",
    "                GRN BLU YEL (the VIC-20's eight",
    "                character colours)",
    "CTRL+9          RVS ON",
    "CTRL+0          RVS OFF",
    "CTRL+`          $06 (CTRL+left arrow)",
    "                Other CTRL keys type nothing,",
    "                as on the VIC-20.",
    "C=+letter       The graphic on the key's left",
    "C=+1 to 8       The shifted digit (! \" # ...)",
    "C=+-            The graphic on -",
    "C=+Shift+= 2 8  The graphics on + @ * (the",
    "                PC keys showing them)",
    "C=+Space or CTRL+Space   Shift+Space ($A0)",
    "Shift+CTRL+2 8 =  Shift+@ * + graphics ($BA $C0",
    "                $DB: the PC's shifted keys type @ * +)",
    "",
    "CTRL with an editing key inserts its code",
    "instead of acting:",
    "CTRL+arrows     {UP} {DOWN} {LEFT} {RIGHT}",
    "CTRL+Home       {HOME}; with Shift, {CLR}",
    "CTRL+Insert     {INST}",
    "CTRL+Delete     {DEL}",
    "CTRL+Enter      Shift+RETURN",
    "CTRL+Esc        RUN/STOP; with Shift, Shift+",
    "                RUN/STOP",
    "CTRL+F1 to F8   {F1} to {F8}",
    "",
    "Shift+C= (or F7) switches between the Graphics",
    "and Mixed case character sets. In quotes, or with",
    "CTRL held too, it also types the code that",
    "switches: {$0E} to Mixed case, {$8E} to Graphics.",
    "",
    "Text and border colours are 0-7, as on the",
    "VIC-20; the screen can be any of the 16.",
];

/// The PET's graphics keyboard.
const PET_HELP: &[&str] = &[
    "PET KEYS (THE GRAPHICS KEYBOARD)",
    "",
    "The PET has no CTRL or C= key: Shift with any key",
    "types a graphic. Here typing follows the PC's",
    "keys, and the right Alt key gives the PET's",
    "shifted graphics (or AltGr: Edit > Preferences).",
    "",
    "a-z             Letters ($41-$5A)",
    "Shift+letter    Graphics, or capitals in Mixed",
    "                case ($C1-$DA)",
    "R.Alt+key       What Shift does on the PET key",
    "                with that character: R.Alt+1 the",
    "                graphic on 1, R.Alt+Shift+1 the one",
    "                on !, R.Alt+A the same as Shift+A",
    "R.Alt+Space     Shift+Space ($A0)",
    "CTRL+Space      The same (a desktop may take Alt+Space)",
    "CTRL+Backspace  Shift+left arrow ($DF; Alt+` may be",
    "                taken by the desktop)",
    "`               Left arrow ($5F)",
    "^               Up arrow ($5E)",
    "\\               \\ (backslash: the PET's $5C)",
    "~               \u{3c0} (pi)",
    "| _ { }         The graphics on \\ - [ ]",
    "",
    "Tab             RVS ON",
    "Shift+Tab       RVS OFF",
    "CTRL+Tab        Next tab stop",
    "",
    "CTRL with an editing key inserts its code",
    "instead of acting:",
    "CTRL+arrows     {UP} {DOWN} {LEFT} {RIGHT}",
    "CTRL+Home       {HOME}; with Shift, {CLR}",
    "CTRL+Insert     {INST}",
    "CTRL+Delete     {DEL}",
    "CTRL+Enter      Shift+RETURN",
    "CTRL+Esc        RUN/STOP; with Shift, Shift+",
    "                RUN/STOP",
    "",
    "Shift+C= (or F7) switches between the Graphics",
    "and Mixed case (business) character sets. In",
    "quotes, or with CTRL held too, it also types the",
    "code that switches: {$0E} to Mixed case, {$8E}",
    "to Graphics (BASIC 4).",
    "",
    "The PET has no colours: green on black. The PET",
    "8032 shows 80 columns of narrower characters.",
];

/// Copyright notice details, for About and Licensing.
const COPYRIGHT_YEAR: &str = "2026";
const COPYRIGHT_HOLDER: &str = "Steve Norton";

/// Where the program looks for character sets (see `load_fonts`).
/// The program's id: its settings folder and desktop name.
const APP_ID: &str = "edit-coco";
const PET_ME: &str = "assets/fonts/Pet-Me";

/// The authors from Cargo.toml, as "A and B" (or "A, B and C").
fn authors() -> String {
    let names: Vec<&str> = env!("CARGO_PKG_AUTHORS").split(':').collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => names.concat(),
    }
}

/// Program details for Help > About.
fn about() -> String {
    format!(
        "Edit CoCo, version {}\n\
         \n\
         A text and BASIC editor for Commodore computer files.\n\
         \n\
         Author: {}\n\
         Copyright \u{a9} {COPYRIGHT_YEAR} {COPYRIGHT_HOLDER}\n\
         \n\
         Licensed under the GNU GPL, version 3 or later.\n\
         See Help > Licensing for details.\n\
         \n\
         WARNING: Use at your own risk. There is no warranty.\n\
         You are responsible for your own files: keep backups.\n\
         The authors are not responsible for lost or damaged\n\
         files, disk images or data.\n\
         \n\
         Source code: {}",
        env!("CARGO_PKG_VERSION"),
        authors(),
        env!("CARGO_PKG_REPOSITORY"),
    )
}

/// Everything in the program and its licences, for Help > Licensing.
fn licensing() -> String {
    format!(
        "EDIT CBM\n\
         Copyright \u{a9} {COPYRIGHT_YEAR} {COPYRIGHT_HOLDER}\n\
         \n\
         This program is free software: you can redistribute it and/or modify \
         it under the terms of the GNU General Public License as published by \
         the Free Software Foundation, either version 3 of the License, or (at \
         your option) any later version. It is distributed in the hope that it \
         will be useful, but WITHOUT ANY WARRANTY; without even the implied \
         warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. The \
         full licence text is at the end of this page.\n\
         \n\
         The source code is available at:\n\
         {}\n\
         \n\
         \n\
         COMMODORE CHARACTER SETS\n\
         \n\
         The characters are drawn from the Pet Me fonts by Kreative \
         Software (Pet Me, Pet Me 64 and Pet Me 128), which come in the \
         \"{PET_ME}\" folder beside the program, with their licence. \
         They are not covered by this program's licence. Your own bitmap \
         character set files (C64.bin, VIC20.bin, PET.bin, C128.bin) in the \
         folder where the settings are kept, or chosen in View > Fonts, \
         are used instead.\n\
         \n\
         INTERFACE FONT\n\
         \n\
         The menus and this page use the system's own fonts. When they can't \
         be found, the built-in Noto Sans and Noto Sans Mono are used, under \
         the SIL Open Font License 1.1:\n\
         \n\
         {}\n\
         \n\
         LIBRARIES BUILT INTO THIS PROGRAM\n\
         \n\
         {}\n\
         \n\
         GNU GENERAL PUBLIC LICENSE\n\
         \n\
         {}",
        env!("CARGO_PKG_REPOSITORY"),
        retro_sdl::ui_font::FALLBACK_LICENSE,
        include_str!("../THIRD_PARTY.txt"),
        include_str!("../../../LICENSE"),
    )
}

/// A folder beside the program, or in a folder above it (the workspace,
/// for `target/debug/edit-coco`), or in the Mac app's `Resources`, or where
/// the Linux installer puts the program's data (`~/.local/share/edit-coco`),
/// or where the .deb puts it (`/usr/share/edit-coco`).
fn find_dir(name: &Path) -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .map(|d| d.join("edit-coco").join(name));
    exe.ancestors()
        .skip(1)
        .take(4)
        .flat_map(|d| [d.join(name), d.join("Resources").join(name)])
        .chain(data)
        .chain(Some(Path::new("/usr/share/edit-coco").join(name)))
        .find(|d| d.is_dir())
}

/// The model's character sets, read when the program starts (never built
/// in): its Pet Me font in `assets/fonts/Pet-Me`, then the user's own
/// bitmap character set, if its file (`font_file`, such as `C64.bin`) is
/// in the folder where the settings are kept, which replaces it. A longer
/// file (the C128's 8K ROM, the 4K PET ROM) gives its first part. Without
/// either, the placeholder boxes are drawn.
fn load_fonts(m: &mut Cbm) {
    let model = m.model();
    if let Some(path) = find_dir(Path::new(PET_ME)).map(|d| d.join(model.ttf_file)) {
        match std::fs::read(&path) {
            Ok(file) => {
                if let Err(e) = m.set_builtin_outline(&file) {
                    eprintln!("edit-coco: {}: {e}", path.display());
                }
            }
            Err(e) => eprintln!("edit-coco: {}: {e}", path.display()),
        }
    }
    let Some(path) =
        retro_sdl::Config::path(APP_ID).and_then(|p| p.parent().map(|d| d.join(model.font_file)))
    else {
        return;
    };
    let Ok(rom) = std::fs::read(&path) else {
        return;
    };
    let rom = &rom[..rom.len().min(m.rom_size())];
    if let Err(e) = m.set_builtin_rom(rom) {
        eprintln!("edit-coco: {}: {e}", path.display());
    }
}

/// The editor's system for a Commodore model.
fn system(model: &'static Model, help: &'static [&'static str]) -> System {
    let mut machine = Cbm::new(model);
    load_fonts(&mut machine);
    let rgb = model.rgb;
    let c = |n: u8| (n, 0);
    System {
        id: model.id,
        machine: Box::new(machine),
        keyboard: Box::new(CbmKeyboard::new(model)),
        // The model's screen at power-on.
        palette: Palette {
            background: rgb(model.background, 0),
            foreground: rgb(model.text, 0),
            border: rgb(model.border, 0),
            warning: (0xFF, 0xA8, 0x40),
            selection: (0xF2, 0xC8, 0x4B),
            selection_text: (0x10, 0x1C, 0x40),
            // Magenta: in neither the C64's palette nor the VIC-20's.
            codes: (0xFF, 0x00, 0xFF),
        },
        // The PET's green on black can't be changed.
        colors: (!model.fixed_colours).then_some(ColorModel {
            hues: model.colours.len() as u8,
            text_hues: model.character_colours,
            border_hues: model.border_colours,
            lums: 1,
            lum_step: 1,
            rgb,
            label: model.label,
            default_text: c(model.text),
            default_background: c(model.background),
            default_border: c(model.border),
        }),
        help,
        line_warning: model.logical_line,
    }
}

/// Each system's introduction (the files in `samples/`), embedded so every
/// package has them: Help > Introduction, and the first run's.
const INTROS: &[(&str, &[u8])] = &[
    (
        "c64",
        include_bytes!("../../../samples/Introduction-C64.SEQ"),
    ),
    (
        "vic20",
        include_bytes!("../../../samples/Introduction-VIC20.SEQ"),
    ),
    (
        "pet",
        include_bytes!("../../../samples/Introduction-PET-40.SEQ"),
    ),
    (
        "pet8032",
        include_bytes!("../../../samples/Introduction-PET-80.SEQ"),
    ),
    (
        "c128",
        include_bytes!("../../../samples/Introduction-C128-40.SEQ"),
    ),
    (
        "c128_80",
        include_bytes!("../../../samples/Introduction-C128-80.SEQ"),
    ),
];

fn main() -> ExitCode {
    let file = std::env::args_os().nth(1).map(PathBuf::from);
    let spec = AppSpec {
        title: "Edit CoCo",
        app_id: APP_ID,
        systems: vec![
            system(&model::C64, C64_HELP),
            system(&model::VIC20, VIC20_HELP),
            system(&model::PET, PET_HELP),
            system(&model::PET8032, PET_HELP),
            system(&model::C128_40, C128_HELP),
            system(&model::C128_80, C128_HELP),
        ],
        disks: Some(Box::new(disk::CbmDisks)),
        icon: b'A',
        intros: INTROS,
        samples: find_dir(Path::new("samples")),
        file_types: OPEN_FILTERS,
        file_types_help: FILE_TYPES,
        repository: env!("CARGO_PKG_REPOSITORY"),
        about: about(),
        licensing: licensing(),
    };
    match retro_sdl::run(spec, file) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("edit-coco: {e}");
            ExitCode::FAILURE
        }
    }
}
