//! User settings, stored as `key = value` lines in the OS config folder:
//!
//! * Linux:   `$XDG_CONFIG_HOME/<app>/settings.txt` (or `~/.config/...`)
//! * Windows: `%APPDATA%\<app>\settings.txt`
//! * macOS:   `~/Library/Application Support/<app>/settings.txt`

use std::collections::BTreeMap;
use std::path::PathBuf;

use retro_core::WrapMode;
use retro_core::print::Paper;

/// Where Open and Save As dialogs start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirMode {
    /// The folder last used in a file dialog.
    Last,
    /// Always `Config::default_dir`.
    Fixed,
}

/// The settings kept for each system: its colours, character set, fonts
/// and line-length warning column. The current system's are in
/// [`Config`]'s own fields; the others wait in [`Config::systems`].
#[derive(Debug, Clone, PartialEq)]
pub struct SystemConfig {
    pub text_color: Option<(u8, u8)>,
    pub background_color: Option<(u8, u8)>,
    pub border_color: Option<(u8, u8)>,
    pub charset: usize,
    pub fonts: [String; 2],
    pub font_builtin: [bool; 2],
    pub line_warning: usize,
    /// The machine's own options (see `Machine::options`), by number.
    pub options: Vec<u8>,
}

impl Default for SystemConfig {
    fn default() -> Self {
        Self {
            text_color: None,
            background_color: None,
            border_color: None,
            charset: 0,
            fonts: Default::default(),
            font_builtin: [true, true],
            line_warning: DEFAULT_LINE_WARNING,
            options: Vec::new(),
        }
    }
}

impl SystemConfig {
    /// Read one `key = value` line of a system's section. Returns false if
    /// the key isn't one of a system's.
    fn parse_line(&mut self, k: &str, v: &str) -> bool {
        match k {
            // A font file means it's in use, unless the line after
            // says built-in.
            "font" => {
                self.fonts[0] = v.to_string();
                self.font_builtin[0] = v.is_empty();
            }
            "font_mixed" => {
                self.fonts[1] = v.to_string();
                self.font_builtin[1] = v.is_empty();
            }
            "font_builtin" => self.font_builtin[0] = v != "off",
            "font_mixed_builtin" => self.font_builtin[1] = v != "off",
            "line_warning" => {
                if let Ok(n) = v.parse::<usize>() {
                    self.line_warning = n.min(MAX_LINE_WARNING);
                }
            }
            "charset" => {
                if let Ok(n) = v.parse::<usize>() {
                    self.charset = n.min(15);
                }
            }
            "options" => {
                self.options = v
                    .split(',')
                    .filter_map(|n| n.trim().parse::<u8>().ok())
                    .collect();
            }
            "text_color" => self.text_color = parse_color(v),
            "background_color" => self.background_color = parse_color(v),
            "border_color" => self.border_color = parse_color(v),
            _ => return false,
        }
        true
    }

    fn to_text(&self) -> String {
        format!(
            "# Font files (character ROMs) for the Graphics and Mixed case sets\n\
             font = {}\n\
             font_builtin = {}\n\
             font_mixed = {}\n\
             font_mixed_builtin = {}\n\
             line_warning = {}\n\
             # charset: 0 = Graphics, 1 = Mixed case\n\
             charset = {}\n\
             # The machine's own choices (e.g. CoCo screen colour), as numbers\n\
             options = {}\n\
             # Colours as number,0 (empty = the machine's default)\n\
             text_color = {}\n\
             background_color = {}\n\
             border_color = {}\n",
            self.fonts[0],
            on_off(self.font_builtin[0]),
            self.fonts[1],
            on_off(self.font_builtin[1]),
            self.line_warning,
            self.charset,
            self.options
                .iter()
                .map(u8::to_string)
                .collect::<Vec<_>>()
                .join(","),
            color_text(self.text_color),
            color_text(self.background_color),
            color_text(self.border_color),
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    /// The system last chosen (its id), which a new window starts in.
    pub system: String,
    /// The other systems' settings, by id. (The current system's are in
    /// the fields below; [`Config::store`] copies them in here.)
    pub systems: BTreeMap<String, SystemConfig>,
    /// The right Alt key sets character attributes (else AltGr, or on a
    /// Mac Option, typing characters). Left Alt is always the system's.
    pub right_alt_attr: bool,
    /// On a Mac: the left Control key is a CTRL key too (laptops have no
    /// right one). Off leaves it to macOS.
    pub left_control: bool,
    pub wrap: WrapMode,
    /// Pixels per font pixel.
    pub scale: u32,
    /// Draw characters past `line_warning` in the warning colour.
    pub line_warning_on: bool,
    /// The last column allowed before the warning (1-based count).
    pub line_warning: usize,
    /// Character set index (0 = the machine's standard set).
    pub charset: usize,
    /// The machine's own options, by number (`Machine::option_values`).
    pub options: Vec<u8>,
    pub dir_mode: DirMode,
    /// The fixed starting folder (`DirMode::Fixed`).
    pub default_dir: String,
    /// The folder last used in a file dialog (`DirMode::Last`).
    pub last_dir: String,
    /// Write the settings file when the program exits.
    pub save_on_exit: bool,
    /// Text and background colours as (hue, luminance); `None` = default.
    pub text_color: Option<(u8, u8)>,
    pub background_color: Option<(u8, u8)>,
    pub border_color: Option<(u8, u8)>,
    /// Flash the cursor.
    /// Show editor line numbers in a column left of the text.
    pub line_numbers: bool,
    /// The cursor can go into empty space (past the end of a line, below
    /// the last line); text is padded with spaces only when typed.
    pub free_cursor: bool,
    /// Show control codes outside quotes; when off they take no room on
    /// screen.
    pub show_codes: bool,
    /// Colour and reverse codes colour and reverse the text after them.
    pub act_on_codes: bool,
    /// Draw control codes in a colour of their own, so they stand out.
    pub highlight_codes: bool,
    /// The font file last loaded for each character set (empty: none
    /// yet), kept while the built-in set is in use.
    pub fonts: [String; 2],
    /// Use the built-in character set rather than the font file.
    pub font_builtin: [bool; 2],
    /// File > Print: paper, rows as wide as the page (else 40 characters),
    /// character size in points, and the page header.
    pub print_paper: Paper,
    pub print_fill: bool,
    pub print_size: u32,
    pub print_header: bool,
    /// Open the PDF in the system's viewer after Print to PDF saves it.
    pub print_open: bool,
    /// Print editor line numbers left of the text.
    pub print_line_numbers: bool,
    /// Print in the screen's colours (else black on white), and on the
    /// screen's background colour (else white paper).
    pub print_colour: bool,
    pub print_screen_paper: bool,
    /// Go to Line counts lines in the editor, not by program line number.
    pub goto_editor_line: bool,
    /// Files opened or saved lately, most recent first.
    pub recent: Vec<String>,
    /// The window's size when it was last closed, in desktop units (not
    /// maximized; `None` = work it out from the zoom), and whether it was
    /// maximized. Kept like `recent`, whatever `save_on_exit` says.
    pub window_size: Option<(u32, u32)>,
    pub window_maximized: bool,
}

/// How many recent files the File menu lists.
pub const MAX_RECENT: usize = 6;

impl Config {
    /// The warning column, or `None` when the warning is off.
    pub fn warning_column(&self) -> Option<usize> {
        (self.line_warning_on && self.line_warning > 0).then_some(self.line_warning)
    }

    /// The folder file dialogs should start in, if it exists.
    pub fn start_dir(&self) -> Option<PathBuf> {
        let d = match self.dir_mode {
            DirMode::Last => &self.last_dir,
            DirMode::Fixed => &self.default_dir,
        };
        let p = PathBuf::from(d);
        (!d.is_empty() && p.is_dir()).then_some(p)
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            system: String::new(),
            systems: BTreeMap::new(),
            right_alt_attr: true,
            left_control: true,
            wrap: WrapMode::Native,
            scale: 2,
            line_warning_on: true,
            line_warning: DEFAULT_LINE_WARNING,
            charset: 0,
            options: Vec::new(),
            dir_mode: DirMode::Last,
            default_dir: String::new(),
            last_dir: String::new(),
            save_on_exit: true,
            text_color: None,
            background_color: None,
            border_color: None,
            line_numbers: false,
            free_cursor: false,
            show_codes: false,
            act_on_codes: true,
            highlight_codes: false,
            fonts: Default::default(),
            font_builtin: [true, true],
            print_paper: Paper::Letter,
            print_fill: true,
            print_size: DEFAULT_PRINT_SIZE,
            print_header: true,
            print_open: true,
            print_line_numbers: false,
            print_colour: false,
            print_screen_paper: false,
            goto_editor_line: true,
            recent: Vec::new(),
            window_size: None,
            window_maximized: false,
        }
    }
}

pub const MIN_SCALE: u32 = 1;
pub const MAX_SCALE: u32 = 8;
/// The longest line a program can type in: the screen editor's logical line: 2 rows of 40 characters.
pub const DEFAULT_LINE_WARNING: usize = 80;
pub const MAX_LINE_WARNING: usize = 9999;
/// Print character sizes, in points.
pub const DEFAULT_PRINT_SIZE: u32 = 12;
pub const MIN_PRINT_SIZE: u32 = 5;
pub const MAX_PRINT_SIZE: u32 = 24;

/// The smallest window size kept in the settings, so a damaged file
/// can't open a window too small to use (the minimum size applies too).
const MIN_WINDOW: u32 = 200;
const MAX_WINDOW: u32 = 20_000;

/// "1280x800" -> (1280, 800).
fn parse_size(v: &str) -> Option<(u32, u32)> {
    let (w, h) = v.split_once('x')?;
    let (w, h): (u32, u32) = (w.trim().parse().ok()?, h.trim().parse().ok()?);
    let ok = |n: u32| (MIN_WINDOW..=MAX_WINDOW).contains(&n);
    (ok(w) && ok(h)).then_some((w, h))
}

/// "9,2" -> (9, 2).
fn parse_color(v: &str) -> Option<(u8, u8)> {
    let (h, l) = v.split_once(',')?;
    Some((h.trim().parse().ok()?, l.trim().parse().ok()?))
}

fn color_text(c: Option<(u8, u8)>) -> String {
    c.map(|(h, l)| format!("{h},{l}")).unwrap_or_default()
}

impl Config {
    pub fn path(app_id: &str) -> Option<PathBuf> {
        let env = |k: &str| {
            std::env::var_os(k)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from)
        };
        let base = if cfg!(windows) {
            env("APPDATA")?
        } else if cfg!(target_os = "macos") {
            env("HOME")?.join("Library/Application Support")
        } else {
            env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| h.join(".config")))?
        };
        Some(base.join(app_id).join("settings.txt"))
    }

    /// Load settings; missing or unreadable values fall back to defaults.
    pub fn load(app_id: &str) -> Self {
        Self::path(app_id)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| Self::parse(&s))
            .unwrap_or_default()
    }

    pub fn parse(text: &str) -> Self {
        let mut c = Self::default();
        // The system section being read, if any: `[coco32]` starts one.
        let mut section: Option<String> = None;
        for line in text.lines() {
            let t = line.trim();
            if let Some(id) = t.strip_prefix('[').and_then(|r| r.strip_suffix(']')) {
                section = Some(id.trim().to_string());
                c.systems.entry(id.trim().to_string()).or_default();
                continue;
            }
            let Some((k, v)) = line.split_once('=') else {
                continue;
            };
            let v = v.trim();
            if let Some(id) = &section {
                let sc = c.systems.get_mut(id).expect("added at the section line");
                if sc.parse_line(k.trim(), v) {
                    continue;
                }
            }
            match k.trim() {
                "system" => c.system = v.to_string(),
                // (CTRL is the right Ctrl, the attribute key the right Alt.)
                "left_control" => c.left_control = v != "off",
                "right_alt" => match v {
                    "attr" | "cbm" => c.right_alt_attr = true,
                    "altgr" => c.right_alt_attr = false,
                    _ => {}
                },
                "line_numbers" => c.line_numbers = v == "on",
                "free_cursor" => c.free_cursor = v != "off",
                "show_codes" => c.show_codes = v != "off",
                "act_on_codes" => c.act_on_codes = v != "off",
                "highlight_codes" => c.highlight_codes = v == "on",
                "wrap" => match v {
                    "native" => c.wrap = WrapMode::Native,
                    "window" => c.wrap = WrapMode::Window,
                    _ => {}
                },
                "scale" => {
                    if let Ok(n) = v.parse::<u32>() {
                        c.scale = n.clamp(MIN_SCALE, MAX_SCALE);
                    }
                }
                "line_warning_on" => c.line_warning_on = v != "off",
                "dir_mode" => match v {
                    "last" => c.dir_mode = DirMode::Last,
                    "fixed" => c.dir_mode = DirMode::Fixed,
                    _ => {}
                },
                "default_dir" => c.default_dir = v.to_string(),
                "last_dir" => c.last_dir = v.to_string(),
                "save_on_exit" => c.save_on_exit = v != "off",
                "print_paper" => match v {
                    "letter" => c.print_paper = Paper::Letter,
                    "a4" => c.print_paper = Paper::A4,
                    _ => {}
                },
                "print_width" => c.print_fill = v == "page",
                "print_size" => {
                    if let Ok(n) = v.parse::<u32>() {
                        c.print_size = n.clamp(MIN_PRINT_SIZE, MAX_PRINT_SIZE);
                    }
                }
                "print_header" => c.print_header = v != "off",
                "print_open" => c.print_open = v != "off",
                "print_line_numbers" => c.print_line_numbers = v == "on",
                "print_colour" => c.print_colour = v == "on",
                "print_paper_colour" => c.print_screen_paper = v == "screen",
                "goto_editor_line" => c.goto_editor_line = v != "off",
                "recent" => {
                    if !v.is_empty() && c.recent.len() < MAX_RECENT {
                        c.recent.push(v.to_string());
                    }
                }
                "window_size" => c.window_size = parse_size(v),
                "window_maximized" => c.window_maximized = v == "on",
                _ => {}
            }
        }
        c.load_current();
        c
    }

    pub fn to_text(&self) -> String {
        format!(
            "# Retro editor settings\n\
             # The right Alt key: attr (sets attributes) | altgr (types characters)\n\
             right_alt = {}\n\
             # Mac only: the left Control key is also a CTRL key (on | off)\n\
             left_control = {}\n\
             line_numbers = {}\n\
             # The cursor can go into empty space and type there (on | off)\n\
             free_cursor = {}\n\
             # Colour and reverse codes: shown, and acting on the text\n\
             show_codes = {}\n\
             act_on_codes = {}\n\
             # Control codes in a colour of their own\n\
             highlight_codes = {}\n\
             # wrap: native (40 columns) | window\n\
             wrap = {}\n\
             scale = {}\n\
             # Highlight characters past line_warning\n\
             line_warning_on = {}\n\
             # dir_mode: last (folder last used) | fixed (default_dir)\n\
             dir_mode = {}\n\
             default_dir = {}\n\
             last_dir = {}\n\
             save_on_exit = {}\n\
             # File > Print: paper letter | a4; width 40 | page; size in points\n\
             print_paper = {}\n\
             print_width = {}\n\
             print_size = {}\n\
             print_header = {}\n\
             print_open = {}\n\
             print_line_numbers = {}\n\
             # print_colour on | off; print_paper_colour white | screen\n\
             print_colour = {}\n\
             print_paper_colour = {}\n\
             # Go to Line: on = line in the editor, off = program line number\n\
             goto_editor_line = {}\n\
             # The window when last closed: width x height (empty = from the zoom)\n\
             window_size = {}\n\
             window_maximized = {}\n\
             # Recent files, most recent first\n\
             {}\
             # The system a new window starts in, then each system's own settings\n\
             system = {}\n\
             {}",
            if self.right_alt_attr { "attr" } else { "altgr" },
            on_off(self.left_control),
            on_off(self.line_numbers),
            on_off(self.free_cursor),
            on_off(self.show_codes),
            on_off(self.act_on_codes),
            on_off(self.highlight_codes),
            match self.wrap {
                WrapMode::Native => "native",
                WrapMode::Window => "window",
            },
            self.scale,
            on_off(self.line_warning_on),
            match self.dir_mode {
                DirMode::Last => "last",
                DirMode::Fixed => "fixed",
            },
            self.default_dir,
            self.last_dir,
            on_off(self.save_on_exit),
            match self.print_paper {
                Paper::Letter => "letter",
                Paper::A4 => "a4",
            },
            if self.print_fill { "page" } else { "40" },
            self.print_size,
            on_off(self.print_header),
            on_off(self.print_open),
            on_off(self.print_line_numbers),
            on_off(self.print_colour),
            if self.print_screen_paper {
                "screen"
            } else {
                "white"
            },
            on_off(self.goto_editor_line),
            self.window_size
                .map(|(w, h)| format!("{w}x{h}"))
                .unwrap_or_default(),
            on_off(self.window_maximized),
            self.recent
                .iter()
                .map(|p| format!("recent = {p}\n"))
                .collect::<String>(),
            self.system,
            self.with_current_stored()
                .systems
                .iter()
                .map(|(id, sc)| format!("\n[{id}]\n{}", sc.to_text()))
                .collect::<String>(),
        )
    }

    /// The current system's settings, from the fields that hold them.
    pub fn current(&self) -> SystemConfig {
        SystemConfig {
            text_color: self.text_color,
            background_color: self.background_color,
            border_color: self.border_color,
            charset: self.charset,
            options: self.options.clone(),
            fonts: self.fonts.clone(),
            font_builtin: self.font_builtin,
            line_warning: self.line_warning,
        }
    }

    /// Copy the current system's settings into [`Config::systems`].
    pub fn store(&mut self) {
        if !self.system.is_empty() {
            self.systems.insert(self.system.clone(), self.current());
        }
    }

    fn with_current_stored(&self) -> Config {
        let mut c = self.clone();
        c.store();
        c
    }

    /// Put system `id`'s settings in the fields that hold the current
    /// system's (defaults if it has none yet). Returns whether it had any.
    fn load_current(&mut self) -> bool {
        let saved = self.systems.get(&self.system).cloned();
        let had = saved.is_some();
        let sc = saved.unwrap_or_default();
        self.text_color = sc.text_color;
        self.background_color = sc.background_color;
        self.border_color = sc.border_color;
        self.charset = sc.charset;
        self.options = sc.options;
        self.fonts = sc.fonts;
        self.font_builtin = sc.font_builtin;
        self.line_warning = sc.line_warning;
        had
    }

    /// Change to system `id`: keep the current system's settings, then
    /// load `id`'s. Returns whether `id` had settings saved.
    pub fn switch_to(&mut self, id: &str) -> bool {
        self.store();
        self.system = id.to_string();
        self.load_current()
    }

    /// The settings to write for a window that started with `initial` and
    /// now has `self`, when the file now holds `on_disk` (another window
    /// may have saved since): the settings this window changed, over the
    /// ones on disk. `opened` are the files this window opened or saved,
    /// most recent first; they go before the others in the recent list.
    /// The window size is always this window's: the last one closed wins.
    pub fn merged(&self, initial: &Config, on_disk: Config, opened: &[String]) -> Config {
        // Compare whole systems' settings, wherever they're held.
        let me = self.with_current_stored();
        let initial = initial.with_current_stored();
        let mut out = on_disk;
        out.store();
        // Every field, so a new one can't be forgotten here. The current
        // system's settings are compared in `systems`.
        let Config {
            system,
            systems,
            right_alt_attr,
            left_control,
            wrap,
            scale,
            line_warning_on,
            line_warning: _,
            charset: _,
            options: _,
            dir_mode,
            default_dir,
            last_dir,
            save_on_exit,
            text_color: _,
            background_color: _,
            border_color: _,
            line_numbers,
            free_cursor,
            show_codes,
            act_on_codes,
            highlight_codes,
            fonts: _,
            font_builtin: _,
            print_paper,
            print_fill,
            print_size,
            print_header,
            print_open,
            print_line_numbers,
            print_colour,
            print_screen_paper,
            goto_editor_line,
            recent: _,
            window_size,
            window_maximized,
        } = &me;
        macro_rules! changed {
            ($($f:ident),*) => {
                $(if *$f != initial.$f {
                    out.$f = $f.clone();
                })*
            };
        }
        changed!(
            system,
            right_alt_attr,
            left_control,
            wrap,
            scale,
            line_warning_on,
            dir_mode,
            default_dir,
            last_dir,
            save_on_exit,
            line_numbers,
            free_cursor,
            show_codes,
            act_on_codes,
            highlight_codes,
            print_paper,
            print_fill,
            print_size,
            print_header,
            print_open,
            print_line_numbers,
            print_colour,
            print_screen_paper,
            goto_editor_line
        );
        for (id, sc) in systems {
            if initial.systems.get(id) != Some(sc) {
                out.systems.insert(id.clone(), sc.clone());
            }
        }
        let mut recent: Vec<String> = opened.to_vec();
        for p in std::mem::take(&mut out.recent) {
            if !recent.contains(&p) {
                recent.push(p);
            }
        }
        recent.truncate(MAX_RECENT);
        out.recent = recent;
        out.window_size = *window_size;
        out.window_maximized = *window_maximized;
        out.load_current();
        out
    }

    pub fn save(&self, app_id: &str) -> Result<(), String> {
        let path = Self::path(app_id).ok_or("no config folder")?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, self.to_text()).map_err(|e| e.to_string())
    }
}

fn on_off(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        let c = Config {
            system: "vic20".into(),
            free_cursor: false,
            systems: BTreeMap::from([(
                "c64".to_string(),
                SystemConfig {
                    text_color: Some((1, 0)),
                    charset: 1,
                    ..SystemConfig::default()
                },
            )]),
            right_alt_attr: false,
            left_control: false,
            line_numbers: true,
            show_codes: false,
            act_on_codes: false,
            highlight_codes: true,
            fonts: ["/home/me/BIG.FNT".into(), "/home/me/X.FNT".into()],
            font_builtin: [false, true],
            wrap: WrapMode::Window,
            scale: 2,
            line_warning_on: false,
            line_warning: 80,
            charset: 1,
            options: vec![1, 0],
            dir_mode: DirMode::Fixed,
            default_dir: "/home/me/atari files".into(),
            last_dir: "C:\\Atari".into(),
            save_on_exit: false,
            text_color: Some((12, 7)),
            background_color: None,
            border_color: Some((3, 4)),
            print_paper: Paper::A4,
            print_fill: true,
            print_size: 8,
            print_header: false,
            print_open: false,
            print_line_numbers: true,
            print_colour: true,
            print_screen_paper: true,
            goto_editor_line: true,
            recent: vec!["/home/me/PROG.BAS".into(), "C:\\Atari\\GAME.TUR".into()],
            window_size: Some((1280, 800)),
            window_maximized: true,
        };
        // The current system's settings come back in their own section.
        let back = Config::parse(&c.to_text());
        assert_eq!(back, c.with_current_stored());
        assert_eq!(back.systems.len(), 2);
        assert_eq!(back.text_color, Some((12, 7)));
    }

    #[test]
    fn each_system_keeps_its_own_settings() {
        let mut c = Config::default();
        assert!(!c.switch_to("c64"));
        c.text_color = Some((1, 0));
        c.charset = 1;
        // The VIC-20 has none yet: defaults.
        assert!(!c.switch_to("vic20"));
        assert_eq!((c.text_color, c.charset), (None, 0));
        c.border_color = Some((3, 0));
        // Back to the C64: its own again.
        assert!(c.switch_to("c64"));
        assert_eq!(
            (c.text_color, c.charset, c.border_color),
            (Some((1, 0)), 1, None)
        );
        assert_eq!(c.systems["vic20"].border_color, Some((3, 0)));
    }

    #[test]
    fn merging_keeps_each_systems_changes() {
        let mut initial = Config::default();
        initial.switch_to("c64");
        // Another window, in VIC-20 mode, changed the VIC-20's text colour.
        let mut on_disk = initial.clone();
        on_disk.switch_to("vic20");
        on_disk.text_color = Some((2, 0));
        on_disk.switch_to("c64");
        let on_disk = Config::parse(&on_disk.to_text());
        // This window changed the C64's.
        let mut mine = initial.clone();
        mine.text_color = Some((5, 0));
        let m = mine.merged(&initial, on_disk, &[]);
        assert_eq!(m.text_color, Some((5, 0)));
        assert_eq!(m.systems["vic20"].text_color, Some((2, 0)));
    }

    #[test]
    fn merging_keeps_other_windows_changes() {
        let initial = Config::default();
        // Another window changed the zoom and opened a file since.
        let on_disk = Config {
            scale: 4,
            recent: vec!["B.BAS".into(), "A.BAS".into()],
            ..Config::default()
        };
        // This one only turned line numbers on, and opened C.BAS.
        let mine = Config {
            line_numbers: true,
            ..Config::default()
        };
        let m = mine.merged(&initial, on_disk, &["C.BAS".into(), "A.BAS".into()]);
        assert_eq!(m.scale, 4);
        assert!(m.line_numbers);
        assert_eq!(m.recent, ["C.BAS", "A.BAS", "B.BAS"]);
    }

    #[test]
    fn window_size_is_the_last_window_closed() {
        let initial = Config::default();
        let on_disk = Config {
            window_size: Some((900, 700)),
            ..Config::default()
        };
        let mine = Config {
            window_size: Some((1280, 800)),
            window_maximized: true,
            ..Config::default()
        };
        let m = mine.merged(&initial, on_disk, &[]);
        assert_eq!(m.window_size, Some((1280, 800)));
        assert!(m.window_maximized);
    }

    #[test]
    fn bad_window_sizes_are_ignored() {
        for v in [
            "",
            "1280",
            "1280x",
            "x800",
            "0x0",
            "50x50",
            "1280x99999",
            "axb",
        ] {
            assert_eq!(
                Config::parse(&format!("window_size = {v}")).window_size,
                None,
                "{v}"
            );
        }
        assert_eq!(
            Config::parse("window_size = 1280 x 800").window_size,
            Some((1280, 800))
        );
    }

    #[test]
    fn old_control_key_settings_are_ignored() {
        let c = Config::parse("control_key = left_alt\ncommodore_key_side = right");
        assert!(c.right_alt_attr);
        assert!(!Config::parse("right_alt = altgr").right_alt_attr);
        assert!(Config::default().left_control);
        assert!(!Config::parse("left_control = off").left_control);
    }

    #[test]
    fn defaults() {
        let c = Config::default();
        // Printing: Letter, page width, 12 point, header, open after saving.
        assert_eq!(c.print_paper, Paper::Letter);
        assert!(c.print_fill && c.print_header && c.print_open);
        assert_eq!(c.print_size, 12);
        // Preferences.
        assert_eq!(c.scale, 2);
        assert_eq!(
            (c.text_color, c.background_color, c.border_color),
            (None, None, None)
        );
        assert_eq!(c.charset, 0);
        assert_eq!(c.wrap, WrapMode::Native);
        assert!(c.right_alt_attr);
        assert!(c.line_warning_on);
        assert_eq!(c.line_warning, 80);
        assert_eq!(c.dir_mode, DirMode::Last);
        assert!(c.save_on_exit);
        // Go to Line counts editor lines.
        assert!(c.goto_editor_line);
        // Fonts: the built-in ones, no files.
        assert_eq!(c.fonts, [String::new(), String::new()]);
        assert_eq!(c.font_builtin, [true, true]);
    }

    #[test]
    fn bad_values_use_defaults() {
        let c = Config::parse("right_alt = shift\nscale = 99\nnonsense");
        assert!(c.right_alt_attr);
        assert_eq!(c.scale, MAX_SCALE);
    }
}
