//! The Preferences page: a small form drawn in the window.
//!
//! Changes apply immediately. They're written to the settings file by the
//! "Save Preferences" button, or on exit when "Save preferences on exit" is
//! ticked.

use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{BlendMode, Canvas};
use sdl2::video::Window;

use crate::line_edit::{Edges, Sel};
use crate::menu::THEME;
use crate::ui_font::UiFont;

/// The controls.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Wrap,
    FreeCursor,
    LineNumbers,
    Zoom,
    FgHue,
    FgLum,
    BgHue,
    BgLum,
    BrdHue,
    BrdLum,
    ResetColors,
    Charset,
    /// One of the machine's own choices (the CoCo's screen colour).
    MachineOption(u8),
    RightAlt,
    LeftControl,
    WarnOn,
    WarnCol,
    DirMode,
    DirPath,
    Browse,
    SaveOnExit,
    Defaults,
    SaveNow,
    Close,
}

/// The controls in Tab order. Colour controls only appear when the
/// machine has a colour model.
fn order(colors: bool, lums: bool, options: usize) -> Vec<Field> {
    use Field::*;
    let mut v = vec![Wrap, FreeCursor, LineNumbers, Zoom];
    if colors && lums {
        v.extend([FgHue, FgLum, BgHue, BgLum, BrdHue, BrdLum, ResetColors]);
    } else if colors {
        v.extend([FgHue, BgHue, BrdHue, ResetColors]);
    }
    v.extend((0..options).map(|n| MachineOption(n as u8)));
    v.extend([Charset, RightAlt]);
    if cfg!(target_os = "macos") {
        v.push(LeftControl);
    }
    v.extend([WarnOn, WarnCol]);
    v.extend([
        DirMode, DirPath, Browse, SaveOnExit, Defaults, SaveNow, Close,
    ]);
    v
}

pub use crate::widgets::Op;
use crate::widgets::Ui;

/// The values the page shows.
pub struct View<'a> {
    /// The window's system, e.g. "CoCo 40 Columns": colours, character set and line
    /// warning are its own.
    pub system: &'a str,
    pub native: bool,
    pub native_label: String,
    pub free_cursor: bool,
    pub line_numbers: bool,
    pub scale: u32,
    pub charsets: &'a [&'a str],
    pub charset: usize,
    /// Right Alt sets attributes (else AltGr).
    pub right_alt_attr: bool,
    /// Mac: the left Control key is a CTRL key.
    pub left_control: bool,
    pub warn_on: bool,
    pub warn_col: usize,
    pub dir_fixed: bool,
    pub dir_path: &'a str,
    pub dir_sel: Sel,
    pub save_on_exit: bool,
    pub colors: Option<ColorView>,
    /// The machine's own choices.
    pub options: Vec<MachineOptionView>,
}

/// One of the machine's choices as the page shows it.
pub struct MachineOptionView {
    pub title: String,
    pub choices: Vec<String>,
    pub value: usize,
}

/// The text, background and border colour choices.
pub struct ColorView {
    /// (hue, luminance as displayed, colour, label such as "$94").
    pub text: (u8, u8, Color, String),
    pub background: (u8, u8, Color, String),
    pub border: (u8, u8, Color, String),
    /// Whether colours have a luminance as well as a hue.
    pub lums: bool,
}

pub struct Prefs {
    order: Vec<Field>,
    /// Index into `order`.
    focus: usize,
    /// Clickable spots from the last draw.
    hits: Vec<(Rect, Field, Op)>,
    /// Where the folder box's characters fell, for clicks.
    edges: Vec<(Field, Edges)>,
}

impl Prefs {
    /// `lums`: the colours have luminances to choose (the Atari's), not
    /// just a list of colours.
    pub fn new(colors: bool, lums: bool, options: usize) -> Self {
        Self {
            order: order(colors, lums, options),
            focus: 0,
            hits: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn focused(&self) -> Field {
        self.order[self.focus]
    }

    pub fn focus_on(&mut self, f: Field) {
        self.focus = self.order.iter().position(|&o| o == f).unwrap_or(0);
    }

    pub fn move_focus(&mut self, dir: isize) {
        let n = self.order.len() as isize;
        self.focus = (self.focus as isize + dir).rem_euclid(n) as usize;
    }

    pub fn hit(&self, x: i32, y: i32) -> Option<(Field, Op)> {
        self.hits
            .iter()
            .find(|(r, ..)| r.contains_point((x, y)))
            .map(|&(_, f, op)| (f, op))
    }

    /// The character boundary of a text field nearest to pixel `x`.
    pub fn text_offset(&self, field: Field, x: i32) -> Option<usize> {
        self.edges
            .iter()
            .find(|(f, _)| *f == field)
            .and_then(|(_, e)| e.at(x))
    }

    pub fn draw(
        &mut self,
        canvas: &mut Canvas<Window>,
        font: &mut UiFont,
        v: &View,
        (width, height): (u32, u32),
        pad: i32,
    ) {
        let t = &THEME;
        canvas.set_blend_mode(BlendMode::BLEND);
        canvas.set_draw_color(Color::RGBA(0, 0, 0, 90));
        let _ = canvas.fill_rect(None);
        canvas.set_blend_mode(BlendMode::NONE);

        let lh = font.line_height();
        let row = row_height(lh, pad);
        let rows = rows(v.colors.is_some(), &v.options);
        let label_w = label_width(font, &rows);
        let (full_w, h) = page_size(font, pad, v);
        let w = full_w.min(width as i32 - pad * 4);
        let title_h = lh + pad * 2;
        let x0 = (width as i32 - w) / 2;
        let y0 = ((height as i32 - h) / 2).max(0);

        let frame = Rect::new(x0, y0, w as u32, h as u32);
        canvas.set_draw_color(Color::RGB(0xFF, 0xFF, 0xFF));
        let _ = canvas.fill_rect(frame);
        canvas.set_draw_color(t.bar);
        let _ = canvas.fill_rect(Rect::new(x0, y0, w as u32, title_h as u32));
        canvas.set_draw_color(t.border);
        let _ = canvas.draw_line((x0, y0 + title_h), (x0 + w - 1, y0 + title_h));
        let _ = canvas.draw_rect(frame);
        let title = format!("Preferences ({})", v.system);
        font.draw(canvas, x0 + pad * 4, y0 + pad, &title, t.text);

        self.hits.clear();
        let focused = self.focused();
        let mut ui = Ui {
            canvas,
            font,
            pad,
            lh,
            focus: focused,
            hits: &mut self.hits,
            rings: Vec::new(),
            in_row: |f| matches!(f, Field::Browse | Field::ResetColors),
            edges: Vec::new(),
        };
        let lx = x0 + pad * 4;
        let cx = lx + label_w + pad * 6;
        let mut y = y0 + title_h + pad * 3;
        for (label, r) in &rows {
            ui.font.draw(ui.canvas, lx, y, label, t.text);
            match r {
                Row::Wrap => {
                    let end = ui.choice(
                        Field::Wrap,
                        cx,
                        y,
                        &[&v.native_label, "Window width"],
                        usize::from(!v.native),
                    );
                    let end = ui.checkbox(
                        Field::FreeCursor,
                        end + pad * 8,
                        y,
                        FREE_CURSOR,
                        v.free_cursor,
                    );
                    ui.checkbox(
                        Field::LineNumbers,
                        end + pad * 8,
                        y,
                        LINE_NUMBERS,
                        v.line_numbers,
                    );
                }
                Row::Zoom => {
                    ui.spinner(Field::Zoom, cx, y, &format!("{}x", v.scale), 3);
                }
                Row::Text | Row::Background | Row::Border => {
                    let c = v.colors.as_ref().expect("row only shown with colours");
                    let (fields, (hue, lum, color, name)) = match r {
                        Row::Text => ((Field::FgHue, Field::FgLum), &c.text),
                        Row::Background => ((Field::BgHue, Field::BgLum), &c.background),
                        _ => ((Field::BrdHue, Field::BrdLum), &c.border),
                    };
                    let fields = (fields.0, c.lums.then_some(fields.1));
                    let end = ui.color_row(cx, y, fields, *hue, *lum, *color, name);
                    if *r == Row::Border {
                        ui.button(Field::ResetColors, end + pad * 4, y, RESET_COLORS);
                    }
                }
                Row::Charset => {
                    ui.choice(Field::Charset, cx, y, v.charsets, v.charset);
                }
                Row::MachineOption(n) => {
                    let o = &v.options[usize::from(*n)];
                    let names: Vec<&str> = o.choices.iter().map(String::as_str).collect();
                    ui.choice(Field::MachineOption(*n), cx, y, &names, o.value);
                }
                Row::LeftControl => {
                    ui.choice(
                        Field::LeftControl,
                        cx,
                        y,
                        &LEFT_CONTROL,
                        usize::from(!v.left_control),
                    );
                }
                Row::RightAlt => {
                    ui.choice(
                        Field::RightAlt,
                        cx,
                        y,
                        &RIGHT_ALT,
                        usize::from(!v.right_alt_attr),
                    );
                }
                Row::Warn => {
                    let after = ui.checkbox(Field::WarnOn, cx, y, "On", v.warn_on);
                    let x = after + pad * 4;
                    let lw = ui.font.draw(ui.canvas, x, y, "after column", t.text);
                    let col = if v.warn_col == 0 {
                        String::new()
                    } else {
                        v.warn_col.to_string()
                    };
                    ui.spinner(Field::WarnCol, x + lw + pad * 2, y, &col, 4);
                }
                Row::Dir => {
                    ui.choice(
                        Field::DirMode,
                        cx,
                        y,
                        &["Last folder used", "This folder:"],
                        usize::from(v.dir_fixed),
                    );
                }
                Row::DirPath => {
                    let bw = ui.font.measure("Browse...") + pad * 4;
                    let fw = x0 + w - pad * 4 - cx - bw - pad * 2;
                    ui.text_field(
                        Field::DirPath,
                        cx,
                        y,
                        fw,
                        v.dir_path,
                        v.dir_sel.cursor,
                        v.dir_sel.anchor,
                    );
                    ui.button(Field::Browse, cx + fw + pad * 2, y, "Browse...");
                }
                Row::Save => {
                    ui.checkbox(
                        Field::SaveOnExit,
                        cx,
                        y,
                        "Save preferences on exit",
                        v.save_on_exit,
                    );
                }
            }
            y += row;
        }

        // Buttons, right-aligned.
        let by = y0 + h - pad * 3 - (lh + pad * 2);
        let close_w = ui.font.measure("Close") + pad * 8;
        let save_w = ui.font.measure("Save Preferences") + pad * 4;
        let bx = x0 + w - pad * 4 - close_w;
        ui.button_w(Field::Close, bx, by, close_w, "Close");
        ui.button_w(
            Field::SaveNow,
            bx - pad * 2 - save_w,
            by,
            save_w,
            "Save Preferences",
        );
        let defaults_w = ui.font.measure("Defaults") + pad * 8;
        ui.button_w(Field::Defaults, lx, by, defaults_w, "Defaults");

        // `row_width` must agree with what was drawn, or controls would
        // spill past the page's edge.
        debug_assert!(
            full_w > w
                || ui
                    .hits
                    .iter()
                    .all(|(r, ..)| r.right() <= x0 + w - pad * 4 + 1),
            "Preferences control drawn past the page edge"
        );

        self.edges = std::mem::take(&mut ui.edges);
        ui.draw_focus();
    }
}

#[derive(PartialEq)]
enum Row {
    MachineOption(u8),
    Wrap,
    Zoom,
    Text,
    Background,
    Border,
    Charset,
    RightAlt,
    LeftControl,
    Warn,
    Dir,
    DirPath,
    Save,
}

/// The labelled rows of the form, top to bottom.
fn rows(colors: bool, options: &[MachineOptionView]) -> Vec<(String, Row)> {
    let mut rows = vec![
        ("Display width".to_string(), Row::Wrap),
        ("Zoom".to_string(), Row::Zoom),
    ];
    if colors {
        rows.push(("Text color".into(), Row::Text));
        rows.push(("Background color".into(), Row::Background));
        rows.push(("Border color".into(), Row::Border));
    }
    for (n, o) in options.iter().enumerate() {
        rows.push((o.title.clone(), Row::MachineOption(n as u8)));
    }
    rows.extend([
        ("Character set".to_string(), Row::Charset),
        ("Right Alt key".to_string(), Row::RightAlt),
    ]);
    if cfg!(target_os = "macos") {
        rows.push(("Left Control key".to_string(), Row::LeftControl));
    }
    rows.push(("Line length warning".to_string(), Row::Warn));
    rows.extend([
        ("Default folder".to_string(), Row::Dir),
        (String::new(), Row::DirPath),
        ("Preferences".to_string(), Row::Save),
    ]);
    rows
}

/// Distance from one row to the next. Controls are a line high with half a
/// pad of breathing room above and below.
fn row_height(lh: i32, pad: i32) -> i32 {
    lh + pad + pad / 2
}

fn label_width(font: &mut UiFont, rows: &[(String, Row)]) -> i32 {
    rows.iter().map(|(l, _)| font.measure(l)).max().unwrap_or(0)
}

const RESET_COLORS: &str = "Default";
const LINE_NUMBERS: &str = "Line numbers";
const FREE_CURSOR: &str = "Free cursor";

/// What the right Alt key does: sets attributes (40 and 80 columns), or AltGr (typing the
/// characters the keyboard layout puts on it).
/// Mac: whether the left Control key is a CTRL key or left to macOS.
const LEFT_CONTROL: [&str; 2] = ["CTRL key", "Left to macOS"];

const RIGHT_ALT: [&str; 2] = [
    "Attributes",
    if cfg!(target_os = "macos") {
        "Option"
    } else {
        "AltGr"
    },
];

/// The page's full size in pixels, before any clipping to the window:
/// wide enough for its widest row.
pub fn page_size(font: &mut UiFont, pad: i32, v: &View) -> (i32, i32) {
    let lh = font.line_height();
    let rows = rows(v.colors.is_some(), &v.options);
    let label_w = label_width(font, &rows);
    let widest = rows
        .iter()
        .map(|(_, r)| row_width(font, pad, v, r))
        .max()
        .unwrap_or(0);
    let buttons = font.measure("Defaults")
        + font.measure("Save Preferences")
        + font.measure("Close")
        + pad * 30;
    let w = (label_w + pad * 6 + widest).max(buttons) + pad * 8;
    let title_h = lh + pad * 2;
    // Title, rows, a small gap, the buttons and the bottom margin.
    let h = title_h + pad * 3 + row_height(lh, pad) * rows.len() as i32 + pad + lh + pad * 5;
    (w, h)
}

/// The width of a row's controls, matching what `Ui` draws.
fn row_width(font: &mut UiFont, p: i32, v: &View, row: &Row) -> i32 {
    let lh = font.line_height();
    let spinner =
        |font: &mut UiFont, chars: usize| lh * 2 + p * 5 + font.measure(&"0".repeat(chars));
    let checkbox = |font: &mut UiFont, label: &str| lh * 2 / 3 + p * 2 + font.measure(label);
    let choice = |font: &mut UiFont, options: &[&str]| {
        let r = lh / 3;
        options
            .iter()
            .map(|o| r * 2 + p + font.measure(o))
            .sum::<i32>()
            + p * 5 * (options.len() as i32 - 1).max(0)
    };
    let lums = v.colors.as_ref().is_some_and(|c| c.lums);
    let color = |font: &mut UiFont, name: &str| {
        let lum = if lums {
            p * 6 + font.measure("Lum") + spinner(font, 2)
        } else {
            0
        };
        lh * 2 + p * 8 + font.measure("Color") + spinner(font, 2) + lum + font.measure(name)
    };
    match row {
        Row::Wrap => {
            choice(font, &[&v.native_label, "Window width"])
                + p * 8
                + checkbox(font, FREE_CURSOR)
                + p * 8
                + checkbox(font, LINE_NUMBERS)
        }
        Row::Zoom => spinner(font, 3),
        Row::Text | Row::Background | Row::Border => {
            let Some(c) = &v.colors else { return 0 };
            let name = match row {
                Row::Text => &c.text.3,
                Row::Background => &c.background.3,
                _ => &c.border.3,
            };
            let mut w = color(font, name);
            if *row == Row::Border {
                w += p * 8 + font.measure(RESET_COLORS);
            }
            w
        }
        Row::Charset => choice(font, v.charsets),
        Row::MachineOption(n) => {
            let names: Vec<&str> = v.options[usize::from(*n)]
                .choices
                .iter()
                .map(String::as_str)
                .collect();
            choice(font, &names)
        }
        Row::RightAlt => choice(font, &RIGHT_ALT),
        Row::LeftControl => choice(font, &LEFT_CONTROL),
        Row::Warn => checkbox(font, "On") + p * 6 + font.measure("after column") + spinner(font, 4),
        Row::Dir => choice(font, &["Last folder used", "This folder:"]),
        // The path field stretches to fill whatever room there is.
        Row::DirPath => font.measure("Browse...") + p * 6 + lh * 8,
        Row::Save => checkbox(font, "Save preferences on exit"),
    }
}
