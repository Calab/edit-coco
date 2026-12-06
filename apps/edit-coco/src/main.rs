//! Edit CoCo: a text and BASIC editor for TRS-80 Color Computer files.
//!
//! Usage: edit-coco [FILE]

// Don't open a console window alongside the editor on Windows.
#![cfg_attr(windows, windows_subsystem = "windows")]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod disk;

use coco::machine::{INVERSE, LOWERCASE};
use coco::{Coco, Model, keyboard::CocoKeyboard, model};
use retro_sdl::{AppSpec, System, render::Palette};

/// The Open and Save dialogs' file types, one per language.
const OPEN_FILTERS: &[(&str, &[&str])] = &[
    ("BASIC programs", &["BAS"]),
    ("CoCo text", &["TXT", "DAT"]),
    ("CoCo screens", &["SCR"]),
];

/// Help > File Types: the extensions for each language.
const FILE_TYPES: &[&str] = &[
    "FILE TYPES",
    "",
    ".BAS  BASIC programs, tokenized as Disk BASIC's SAVE",
    "      writes them: Color BASIC, Extended Color BASIC",
    "      and Disk BASIC",
    ".TXT  CoCo text: a carriage return ($0D) ends each",
    "      line",
    ".DAT  The same",
    ".SCR  A 40 or 80 column document with its attributes",
    "      (colours, underline, flash): SCR, the width, then",
    "      each character and its attribute byte, a $0D",
    "      ending each line. Save asks for it when text has",
    "      attributes; Save as text drops them",
    "",
    "Opening reads a program as LIST shows it. Saving a",
    "program stores each line as typing it in on the",
    "machine would: keywords become tokens outside",
    "strings, REM, ' and DATA; ? is PRINT; lines are",
    "sorted by number, and a number alone deletes its",
    "line. Save warns first about lines it can't store",
    "(no line number). Reopen As picks the BASIC.",
    "",
    "Anything else (binaries and data files too) opens",
    "as text, byte for byte, and saves back unchanged.",
    "",
    "EXPORT AND IMPORT",
    "",
    "File > Export writes PC text, in one of three forms:",
    "",
    "Unicode   UTF-8, every character exact: ASCII and",
    "          the accented characters ($80-$9F) as",
    "          themselves, other codes (graphics blocks)",
    "          in the Private Use Area (U+E000 + code),",
    "          as on the clipboard.",
    "Standard  UTF-8 for any font; the accented",
    "          characters as themselves, graphics and",
    "          other codes become ? (Export warns first).",
    "ASCII     Plain ASCII; other codes as tags, e.g.",
    "          {$8F} for a graphics block.",
    "",
    "File > Import reads a PC text file as CoCo text:",
    "Unicode and ASCII exports come back exactly;",
    "letters the CoCo lacks become the nearest plain one",
    "(n for ñ), other characters ?. Typing and paste do",
    "the same.",
];

const COCO_HELP: &[&str] = &[
    "COCO KEYS",
    "",
    "CTRL is right Ctrl (the left one keeps the editor's",
    "shortcuts). Left Alt opens the menus.",
    "",
    "Letters, digits and punctuation type their ASCII",
    "codes ($20-$7E).",
    "",
    "32 columns: graphics blocks ($80-$FF)",
    "CTRL+0          Next block colour: green, yellow,",
    "                blue, red, white, cyan, magenta,",
    "                orange (shown in the status bar)",
    "CTRL+Q W E R T Y   The blocks, from the empty one",
    "CTRL+A S D F G     to the full one, in the",
    "CTRL+Z X C V B     CoCo's own key order",
    "",
    "All screens: codes the PC keyboard lacks",
    "CTRL+-          127: the underscore (40/80 columns:",
    "                a bar; 32: underscore, or in the",
    "                inverse set an inverse left arrow)",
    "CTRL+6          96: the caret (^) in 40/80 columns",
    "PC ^ and _ type 94 and 95: the up and left arrows",
    "(40/80 columns); the PC backtick types 96.",
    "",
    "40 and 80 columns: attributes (not in BASIC)",
    "Right Alt+1-8   Text colour for what you type, or the",
    "                selection: black, blue, green, cyan,",
    "                red, magenta, yellow, white",
    "Right Alt+Shift+1-8   The same for the background",
    "Right Alt+U     Underline on or off",
    "Right Alt+F     Flash on or off",
    "Right Alt+0     Back to the screen's own colours",
    "The status bar shows the attribute. Attributes are",
    "kept in .SCR files; text and BASIC files have none.",
    "",
    "On a Mac, F1 F4 F5 F6 F7 F8 and Shift+F4 / Shift+F6",
    "are also left Option+Command with K C R O I X L / B.",
    "F5 turns the free cursor on or off: the cursor can",
    "go into empty space and type there.",
    "F6 / Shift+F6 change the screen: green or orange,",
    "and normal or inverted colours (32 columns); the",
    "text and background colour (40 and 80). The same",
    "are in the View menu and Preferences.",
    "Shift+F4 shows or hides the line numbers.",
    "F7 switches between the lower case and inverse",
    "character sets.",
];

/// Copyright notice details, for About and Licensing.
const COPYRIGHT_YEAR: &str = "2026";
const COPYRIGHT_HOLDER: &str = "Steve Norton";

/// The program's id: its settings folder and desktop name.
const APP_ID: &str = "edit-coco";
/// Where the program looks for the HotCoCo fonts (see `load_fonts`).
const HOTCOCO: &str = "assets/fonts/hotcoco";
/// The font for each character set: lower case, then inverse.
const FONT_FILES: [&str; 2] = ["HotCoCoWithT.ttf", "HotCoCo.ttf"];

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
         A text and BASIC editor for TRS-80 Color Computer files.\n\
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
        "EDIT COCO\n\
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
         COCO CHARACTER SETS\n\
         \n\
         The characters are drawn from the HotCoCo fonts by Kreative \
         Software, which come in the \"{HOTCOCO}\" folder beside the program, \
         with their licence. They are not covered by this program's licence.\n\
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

/// The character sets, read when the program starts (never built in): the
/// HotCoCo fonts in `assets/fonts/hotcoco`. Without them, boxes are drawn.
fn load_fonts(m: &mut Coco) {
    let Some(dir) = find_dir(Path::new(HOTCOCO)) else {
        eprintln!("edit-coco: can't find the {HOTCOCO} folder");
        return;
    };
    for (set, name) in [LOWERCASE, INVERSE].into_iter().zip(FONT_FILES) {
        let path = dir.join(name);
        match std::fs::read(&path) {
            Ok(file) => {
                if let Err(e) = m.set_builtin_outline(set, &file) {
                    eprintln!("edit-coco: {}: {e}", path.display());
                }
            }
            Err(e) => eprintln!("edit-coco: {}: {e}", path.display()),
        }
    }
}

/// The editor's system for a video mode.
fn system(model: &'static Model) -> System {
    let mut machine = Coco::new(model);
    load_fonts(&mut machine);
    // The screen at power-on (the machine's own look replaces these; they
    // are the editor's colours for selections and warnings).
    let (paper, dark) = (coco::palette::paper(false), coco::palette::dark(false));
    System {
        id: model.id,
        machine: Box::new(machine),
        keyboard: Box::new(CocoKeyboard::new(model)),
        palette: Palette {
            background: paper,
            foreground: dark,
            border: dark,
            warning: (0xFF, 0x60, 0x00),
            selection: (0x10, 0x28, 0x90),
            selection_text: (0xF0, 0xF0, 0xF0),
            codes: (0x20, 0x20, 0xFF),
        },
        colors: None,
        help: COCO_HELP,
        line_warning: 255,
    }
}

/// Each system's introduction (the files in `samples/`), embedded so every
/// package has them: Help > Introduction, and the first run's.
const INTROS: &[(&str, &[u8])] = &[
    ("coco32", include_bytes!("../../../samples/Intro-32.txt")),
    ("coco40", include_bytes!("../../../samples/Intro-40.scr")),
    ("coco80", include_bytes!("../../../samples/Intro-80.scr")),
];

fn main() -> ExitCode {
    let file = std::env::args_os().nth(1).map(PathBuf::from);
    let spec = AppSpec {
        title: "Edit CoCo",
        app_id: APP_ID,
        systems: model::MODELS.iter().map(|m| system(m)).collect(),
        disks: Some(Box::new(disk::CocoDisks)),
        icon: b'C',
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
