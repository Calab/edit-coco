# Edit CoCo

A text and BASIC editor for TRS-80 Color Computer files, for Linux, Windows
and macOS. It edits CoCo text and tokenized Color BASIC, Extended Color
BASIC and Disk BASIC programs in the CoCo's own 32, 40 and 80 column
screens, and reads and writes the files on RS-DOS, OS-9 and DragonDOS disk
images.

It is built from [Edit CBM](https://github.com/Calab/edit-cbm), and works
the same way wherever the machine allows.

> Version 0.3.2: packages for Linux, macOS and Windows are on the
> [Releases](https://github.com/Calab/edit-coco/releases) page, or build it
> from source (see [Building](#building)).

## Screenshots

The 32 column screen, with its graphics blocks:

![Edit CoCo in 32 columns](assets/screenshots/edit-coco-32.png)

The 40 column screen, where each character has its own colours:

![Edit CoCo in 40 columns](assets/screenshots/edit-coco-40.png)

The 80 column screen:

![Edit CoCo in 80 columns](assets/screenshots/edit-coco-80.png)

## Installing

Download the package for your computer from the
[Releases](https://github.com/Calab/edit-coco/releases) page (or a build
from the Actions page):

| Package                                           | For                                                    |
|---------------------------------------------------|--------------------------------------------------------|
| `edit-coco-0.3.2-windows-x86_64-setup.exe`        | Windows 10 and 11: installer                           |
| `edit-coco-0.3.2-windows-x86_64.zip`              | Windows 10 and 11: unzip and run, nothing installed    |
| `edit-coco-0.3.2-macos-apple-silicon.dmg`         | Macs with M1 or later chips, macOS 11 or later         |
| `edit-coco-0.3.2-macos-apple-silicon.zip`         | Macs with M1 or later chips: unzip and run             |
| `edit-coco-0.3.2-macos-intel.dmg`                 | Older Macs with Intel processors, macOS 10.13 or later |
| `edit-coco-0.3.2-macos-intel.zip`                 | Older Macs with Intel processors: unzip and run        |
| `edit-coco-0.3.2-linux-x86_64.deb`                | 64-bit Debian, Ubuntu, Mint and the like: installer    |
| `edit-coco-0.3.2-linux-x86_64.rpm`                | 64-bit Fedora, openSUSE and the like: installer        |
| `edit-coco-0.3.2-linux-x86_64.tar.gz`             | Any 64-bit Linux: unpack and run `install.sh`          |

- **Windows**: run the setup program and follow the steps. It adds *Edit
  CoCo* to the Start menu (and, if you ask, the desktop), and can be
  removed in Settings > Apps. Or unzip the `.zip` anywhere and run
  `edit-coco.exe`. The program isn't signed, so Windows treats the
  download as untrusted and may refuse to run it. Right-click the setup
  program (or, from the `.zip`, `edit-coco.exe` once unzipped), choose
  *Properties*, tick *Unblock* at the bottom of the General tab and click
  *OK*; then run it.
- **macOS**: open the `.dmg` and drag *Edit CoCo* to Applications. The app
  isn't notarized by Apple, so the first time macOS refuses to open it:
  open *System Settings > Privacy & Security*, scroll down and click
  *Open Anyway* (on older macOS, right-click the app and choose *Open*).
  Or unzip the `.zip` for your Mac anywhere and run *Edit CoCo* from the
  folder; nothing is installed, and the same first-time steps apply.
- **Linux, `.deb`**: double-click it, or run
  `sudo apt install ./edit-coco-0.3.2-linux-x86_64.deb`. *Edit CoCo*
  appears in the applications menu; `sudo apt remove edit-coco` removes it.
- **Linux, `.rpm`**: double-click it, or run
  `sudo dnf install ./edit-coco-0.3.2-linux-x86_64.rpm` (on openSUSE,
  `sudo zypper install ./edit-coco-0.3.2-linux-x86_64.rpm`).
  `sudo dnf remove edit-coco` removes it.
- **Linux, `.tar.gz`**: unpack it and run `./install.sh` in its folder.
  That puts the program in `~/.local/bin` and adds *Edit CoCo* to your
  applications menu with its icon. Or just run `./edit-coco` from the
  folder.

**Sample files** come with every package. Help > Copy Samples... copies
them into an *Edit CoCo Samples* folder inside the folder you choose
(where the program is installed may be read-only), asking before it
replaces a file that differs.

There is no Snap package: Snaps can't reach network drives or folders
outside your home folder, which CoCo files often live on.

## Usage

```
edit-coco FILE.BAS
```

If the file doesn't exist it is created when you save (Ctrl+S). You can also
start the editor without a file and use File > Open.

## Features

- **Three systems**, from the System menu: CoCo 32 columns (the start-up
  screen: lower case, green, zoom 2, no line numbers, a fixed 32 column
  window), CoCo 40 columns and CoCo 80 columns. Each can be a fixed width
  or the window's width (F4).
- **32 columns**: 8x12 characters from the HotCoCo fonts, in the lower case
  set or the inverse capitals (F7), dark text on a green or orange screen
  (View > Screen, F6), with the colours invertible (View > Colors, Shift+F6). The cursor
  cycles through the seven colours that aren't the paper.
- **Graphics blocks** ($80-$FF): the right Ctrl is the CoCo's CTRL key.
  CTRL+0 cycles the block colour (green, yellow, blue, red, white, cyan,
  magenta, orange; shown in the status bar) and CTRL plus
  `Q W E R T Y / A S D F G / Z X C V B` types the sixteen patterns, Q being
  the empty block. On a Mac CTRL is either Control key (Preferences can leave
  the left one to macOS). The left Ctrl keeps the editor's shortcuts.
- **Characters the PC keyboard lacks**: CTRL+`-` types 127, the underscore
  (a bar along the bottom of the cell on 40 and 80 columns), and CTRL+`6` the
  caret (96). The PC's `^` and `_` type 94 and 95, which the 40 and 80 column
  screens draw as the up and left arrows. Bytes $80-$9F are accented
  characters there and $A0-$FF repeat $20-$7F, as on a real CoCo 3.
  Accented letters your keyboard types, or paste and import, become those
  characters when the CoCo 3 has them, or the plain letter (`ñ` becomes `n`);
  copy and export write them back as the accented letters.
- **40 and 80 columns**: black text on a background you choose (View >
  Text / Background, F6 / Shift+F6), a blinking underline cursor, and a character attribute
  for each character: the right Alt with 1-8 sets the text colour for what
  you type or the selection, with Shift the background, U underlines and F
  flashes, 0 clears them. The status bar shows the attribute.
- **Files**:
  - `.BAS`: tokenized Color BASIC, Extended BASIC and Disk BASIC programs,
    edited as LIST shows them and stored as typing the lines in on the
    machine would (checked byte for byte against the CoCo's ROMs in XRoar).
    Reopen As picks the BASIC.
  - `.TXT`, `.DAT`: CoCo text, a carriage return ending each line.
  - `.SCR`: a 40 or 80 column document with its attributes (`SCR`, the
    width, then each character with its attribute byte, a `$0D` ending each
    line). Save asks for it when text has attributes; saving as text drops
    them. Tokenized programs and the 32 column screen have no attributes.
  - Binaries and other data files open as text, byte for byte.
- **Disk images** (RS-DOS, OS-9, DragonDOS, through the
  [coco-disk](https://github.com/Calab/coco-disk) library): open and save
  files, with their types; make new images. An image with a disk on each
  side asks which side to use, and keeps it until another image is opened.
- **Hex view** (View > Hex View, F8): the bytes the file would be saved as.
  On the 32 column screen Tab switches between the offsets and the
  characters.
- **Free cursor** (View > Free Cursor, F5; off by default): the cursor can
  go into empty space, past the end of a line or below the last line, by
  arrow keys or a mouse click, and type there. Spaces and blank lines are
  only added when you type, press Enter or Tab, or paste.
- Line numbers (Shift+F4), Find and Replace, Go to Line, undo and redo, and Print to
  PDF (monochrome, or in colour with the screen's paper or on white,
  attributes and graphics blocks included).

## Hot keys

| Key | Does |
|-----|------|
| F1 | Keyboard help |
| F2 | Save |
| F3 | Find next |
| Shift F3 | Find previous |
| F4 | Fixed columns or the window's width |
| Shift F4 | Line numbers on or off |
| F5 | Free cursor on or off |
| F6 | 32 columns: orange or green screen. 40 and 80 columns: text colour |
| Shift F6 | 32 columns: Normal or inverse colours. 40 and 80 columns: background colour |
| F7 | 32 column character set: lower case or inverse |
| F8 | Hex view |
| F9 | Preferences |
| F10 | Menus |
| CTRL + | Zoom in |
| CTRL - | Zoom out |
| ALT 1-8 | Set forground color attribute |
| ALT 0 | Reset foreground color attribute |
| Shift ALT 1-8 | Set background color attribute |
| Shift ALT 0 | Reset background color attribute |
| CTRL , | Preferences |

On a Mac the same functions are also on the left Option and Command keys with
a letter (the right Option is the attribute key): F1 ⌥⌘K, F4 ⌥⌘C, Shift+F4
⌥⌘L, F5 ⌥⌘R, F6 ⌥⌘O, Shift+F6 ⌥⌘B, F7 ⌥⌘I, F8 ⌥⌘X. (F2, F3, Shift+F3 and F9
are ⌘S, ⌘G, ⇧⌘G and ⌘, as in the menus; the function keys need Fn unless the
Mac is set to use them as standard function keys.) The menus show these keys.

## Building

Install Rust from <https://rustup.rs> and CMake, then:

```
cargo build --release -p edit-coco
```

The program is written to `target/release/edit-coco`. SDL2 is compiled from
source and linked in, so the result doesn't need SDL installed. The coco-disk library
is fetched from GitHub (a pinned release tag) when you build.

The icons in `assets/icons` are the 32 column screen's `A`, drawn from the
font's 8x12 cell. To make them again:

```
cargo run -p fontgen -- icon 00081422223E222200000000 30E830 003800 003800 assets/icons/edit-coco
```

The introductions in `samples/` are made by `python3 tools/make-intros.py`.

## Project layout

| Path | Contents |
|---|---|
| `crates/retro-core` | Machine-independent editor: document, layout, keyboard and disk image interfaces |
| `crates/retro-sdl` | SDL2 window, drawing, pages and settings |
| `crates/coco` | CoCo specifics: the three screens, fonts, colours, keyboard, BASIC and text files |
| `apps/edit-coco` | The program, and its disk images (through the coco-disk library) |
| `tools/fontgen` | Makes icons (and converts pixel fonts to character sets) |
| `assets/` | The interface font, the HotCoCo fonts, the icons and the README screenshots |
| `packaging/` | Release extras: Linux menu entry, .deb and .rpm builders and installer, Windows Inno Setup script, macOS app details |
| `samples/` | Sample files, shipped in every package (Help > Copy Samples) |

`retro-core` and `retro-sdl` began as Edit CBM's and are maintained
separately here. The BASIC test programs in `crates/coco/tests/fixtures`
were saved by the CoCo's own ROMs in XRoar.

## Licences

- The editor's source code is licensed under the GNU General Public License,
  version 3 or later (see `LICENSE`). It comes with no warranty: see the
  warning below.
- The characters are drawn from the HotCoCo fonts in `assets/fonts/hotcoco`,
  under their own licence (`FreeLicense.txt` there).
- The menus and status bar use the system's interface font. When it can't
  be found, the built-in Noto Sans (© Google, SIL Open Font License 1.1, see
  `assets/fonts/ui/OFL.txt`) is used instead.
- The libraries built into the program (SDL2 and Rust crates) are under
  permissive licences (Zlib, MIT, Apache-2.0); they're listed in
  `apps/edit-coco/THIRD_PARTY.txt`. Regenerate it with `tools/third_party.sh`
  after changing dependencies.
- All of these are shown in the editor under Help > Licensing.

## Warning

> [!WARNING]
> **Use at your own risk. There is no warranty.** You are responsible for
> your own files: **keep backups**. The authors are **not responsible for
> lost or damaged files, disk images or data** (see `LICENSE`, sections
> 15 and 16).

## Developed with AI

Edit CoCo was developed with the help of AI. Much of its code, tests and
documentation was written by Claude (Anthropic's AI, used through Claude
Code) working with the author, Steve Norton, who set the goals, decided how
the program should behave, and tested it. The BASIC tokenizers were checked byte for byte
against the CoCo's own ROMs running in XRoar. Each
commit that involved Claude says so in its message. As with any software,
read the licence and keep backups.
