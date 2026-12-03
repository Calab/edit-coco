//! Editing keys for the one-line name boxes (File name, Rename, Volume name
//! and so on): the cursor, a selection, Shift with the movement keys,
//! moving and deleting by words, and Ctrl+A / C / X / V.
//!
//! The text is a list of units: bytes (`u8`) in the machine's codes for the
//! boxes that hold machine names, or characters (`char`) for plain text such
//! as a folder path. A box keeps its text and a [`Sel`]; [`key`] and
//! [`insert`] change them. The clipboard is passed in a [`Clip`], so this
//! code needs no window.

use sdl2::keyboard::Keycode as K;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::Canvas;
use sdl2::video::Window;

use crate::menu::THEME;

/// The modifiers that matter, as the app works them out.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keys {
    pub shift: bool,
    /// The editor's shortcut key: Ctrl on Windows and Linux, Cmd on a Mac.
    pub ctrl: bool,
    /// Option on a Mac (words), which Windows and Linux don't use.
    pub option: bool,
}

/// One unit of text: a byte of machine code, or a character.
pub trait Unit: Copy {
    /// Part of a word, for moving and deleting by words.
    fn is_word(self) -> bool;
    /// The unit as a number, for the undo history (which holds every kind
    /// of text alike).
    fn to_u32(self) -> u32;
    /// The unit a number from [`Unit::to_u32`] stands for.
    fn from_u32(n: u32) -> Self;
}

impl Unit for u8 {
    fn is_word(self) -> bool {
        self.is_ascii_alphanumeric()
    }
    fn to_u32(self) -> u32 {
        u32::from(self)
    }
    fn from_u32(n: u32) -> Self {
        n as u8
    }
}

impl Unit for char {
    fn is_word(self) -> bool {
        self.is_alphanumeric()
    }
    fn to_u32(self) -> u32 {
        u32::from(self)
    }
    fn from_u32(n: u32) -> Self {
        char::from_u32(n).unwrap_or(' ')
    }
}

/// The clipboard, for one key press: `paste` is filled in by the caller
/// (text already in the box's units) when the key is Ctrl+V; `copied` is
/// set by a Ctrl+C or Ctrl+X, for the caller to put on the clipboard.
#[derive(Debug)]
pub struct Clip<T = u8> {
    pub paste: Option<Vec<T>>,
    pub copied: Option<Vec<T>>,
}

impl<T> Default for Clip<T> {
    fn default() -> Self {
        Self {
            paste: None,
            copied: None,
        }
    }
}

/// The most changes a box remembers for Ctrl+Z.
const UNDO_LIMIT: usize = 200;

/// The text and selection at one moment, for undo and redo.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Snap {
    text: Vec<u32>,
    cursor: usize,
    anchor: Option<usize>,
}

impl Snap {
    fn new<T: Unit>(text: &[T], sel: &Sel) -> Self {
        Self {
            text: text.iter().map(|&c| c.to_u32()).collect(),
            cursor: sel.cursor,
            anchor: sel.anchor,
        }
    }

    fn same_text(&self, other: &Snap) -> bool {
        self.text == other.text
    }
}

/// Where the cursor is, and the other end of the selection (if there is
/// one and it isn't empty); also the box's undo and redo history, so a
/// box that wants a fresh start makes a new `Sel` (`Sel::default()` or
/// [`Sel::at_end`]) whenever it is given new text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sel {
    pub cursor: usize,
    pub anchor: Option<usize>,
    /// The left button went down in the box and is still held: moving the
    /// mouse stretches the selection (see [`drag`]). The box clears it when
    /// the button comes up ([`Sel::release`]).
    pub dragging: bool,
    undo: Vec<Snap>,
    redo: Vec<Snap>,
    /// The last change was a typed character, so the next one joins it
    /// in the same undo step.
    typing: bool,
}

impl Sel {
    /// The cursor at the end of text `len` long.
    pub fn at_end(len: usize) -> Self {
        Self {
            cursor: len,
            ..Self::default()
        }
    }

    /// The selected part as (start, end), if any of it is selected.
    pub fn range(&self) -> Option<(usize, usize)> {
        self.anchor
            .filter(|&a| a != self.cursor)
            .map(|a| (a.min(self.cursor), a.max(self.cursor)))
    }

    /// Put the cursor at `cursor` and select back to `anchor`, keeping the
    /// undo history.
    fn set(&mut self, cursor: usize, anchor: Option<usize>) {
        self.cursor = cursor;
        self.anchor = anchor;
    }

    /// The mouse button came up: the drag is over.
    pub fn release(&mut self) {
        self.dragging = false;
    }

    /// Remember `before` as an undo step (joining the last one when
    /// `join`), and forget anything that could have been redone.
    fn remember(&mut self, before: Snap, join: bool) {
        if !join {
            self.undo.push(before);
            if self.undo.len() > UNDO_LIMIT {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }

    fn restore<T: Unit>(&mut self, text: &mut Vec<T>, snap: Snap) {
        *text = snap.text.iter().map(|&n| T::from_u32(n)).collect();
        self.cursor = snap.cursor.min(text.len());
        self.anchor = snap.anchor.map(|a| a.min(text.len()));
        self.typing = false;
    }
}

/// What a box accepts: the code a typed or pasted one becomes (`None`:
/// not allowed) and the longest text.
pub struct Rules<'a, T = u8> {
    pub filter: &'a dyn Fn(T) -> Option<T>,
    pub max: usize,
}

/// The start of the word before `pos` (or of the one `pos` is in).
fn word_left<T: Unit>(text: &[T], mut pos: usize) -> usize {
    while pos > 0 && !text[pos - 1].is_word() {
        pos -= 1;
    }
    while pos > 0 && text[pos - 1].is_word() {
        pos -= 1;
    }
    pos
}

/// The start of the word after `pos`: past this word and what follows it.
fn word_right<T: Unit>(text: &[T], mut pos: usize) -> usize {
    while pos < text.len() && text[pos].is_word() {
        pos += 1;
    }
    while pos < text.len() && !text[pos].is_word() {
        pos += 1;
    }
    pos
}

/// Where each character boundary of a box fell when it was last drawn:
/// (offset in the text, x in pixels). A click picks the nearest.
#[derive(Debug, Clone, Default)]
pub struct Edges(Vec<(usize, i32)>);

impl Edges {
    pub fn new(v: Vec<(usize, i32)>) -> Self {
        Self(v)
    }

    /// The offset of the boundary nearest to pixel `x`, if any was drawn.
    pub fn at(&self, x: i32) -> Option<usize> {
        self.0
            .iter()
            .min_by_key(|(_, ex)| (ex - x).abs())
            .map(|&(offset, _)| offset)
    }
}

/// The character boundary nearest to pixel `x` in a box of machine
/// characters `cell` pixels wide, the text starting at `left`.
pub fn cell_at(x: i32, left: i32, cell: i32, len: usize) -> usize {
    ((x - left + cell / 2).div_euclid(cell.max(1)).max(0) as usize).min(len)
}

/// A mouse click at character boundary `at`: the cursor goes there; with
/// Shift the selection stretches to it; a double click selects the word
/// (or the run of marks) there.
pub fn click<T: Unit>(text: &[T], sel: &mut Sel, at: usize, shift: bool, double: bool) {
    let at = at.min(text.len());
    if double && !text.is_empty() {
        let i = at.min(text.len() - 1);
        let class = text[i].is_word();
        let mut lo = i;
        while lo > 0 && text[lo - 1].is_word() == class {
            lo -= 1;
        }
        let mut hi = i + 1;
        while hi < text.len() && text[hi].is_word() == class {
            hi += 1;
        }
        sel.set(hi, Some(lo));
        sel.dragging = false;
    } else if shift {
        sel.anchor.get_or_insert(sel.cursor.min(text.len()));
        sel.cursor = at;
    } else {
        sel.set(at, None);
        // The button is down: moving the mouse now selects.
        sel.dragging = true;
    }
    sel.typing = false;
}

/// The mouse moved to character boundary `at` with the button still down
/// after a click in the box: select from where the click put the cursor.
pub fn drag<T: Unit>(text: &[T], sel: &mut Sel, at: usize) {
    if sel.dragging {
        let at = at.min(text.len());
        sel.anchor.get_or_insert(sel.cursor.min(text.len()));
        sel.cursor = at;
    }
}

/// `drag` for a box holding a `String`.
pub fn drag_string(text: &str, sel: &mut Sel, at: usize) {
    let v: Vec<char> = text.chars().collect();
    drag(&v, sel, at);
}

/// Delete the selection, if there is one. Whether there was.
fn delete_selection<T>(text: &mut Vec<T>, sel: &mut Sel) -> bool {
    let Some((lo, hi)) = sel.range() else {
        sel.anchor = None;
        return false;
    };
    text.drain(lo..hi);
    sel.set(lo, None);
    true
}

/// Type or paste `codes`: they replace the selection, and the ones the
/// rules refuse (or that won't fit) are left out.
pub fn insert<T: Unit>(text: &mut Vec<T>, sel: &mut Sel, codes: &[T], rules: &Rules<T>) {
    let before = Snap::new(text, sel);
    let single = codes.len() == 1 && sel.range().is_none();
    let join = single && sel.typing;
    insert_inner(text, sel, codes, rules);
    if !before.same_text(&Snap::new(text, sel)) {
        sel.remember(before, join);
        sel.typing = single;
    }
}

fn insert_inner<T: Unit>(text: &mut Vec<T>, sel: &mut Sel, codes: &[T], rules: &Rules<T>) {
    let codes: Vec<T> = codes.iter().filter_map(|&c| (rules.filter)(c)).collect();
    if codes.is_empty() {
        return;
    }
    delete_selection(text, sel);
    sel.cursor = sel.cursor.min(text.len());
    for c in codes {
        if text.len() >= rules.max {
            break;
        }
        text.insert(sel.cursor, c);
        sel.cursor += 1;
    }
}

/// An editing key. Whether the box used it. Ctrl+Z undoes the last
/// change; Ctrl+Y and Ctrl+Shift+Z redo it.
pub fn key<T: Unit>(
    text: &mut Vec<T>,
    sel: &mut Sel,
    k: K,
    keys: Keys,
    clip: &mut Clip<T>,
    rules: &Rules<T>,
) -> bool {
    let undo = keys.ctrl && !keys.shift && k == K::Z;
    let redo = keys.ctrl && (k == K::Y || (keys.shift && k == K::Z));
    if undo || redo {
        let now = Snap::new(text, sel);
        let from = if undo { &mut sel.undo } else { &mut sel.redo };
        if let Some(snap) = from.pop() {
            let to = if undo { &mut sel.redo } else { &mut sel.undo };
            to.push(now);
            sel.restore(text, snap);
        }
        return true;
    }
    let before = Snap::new(text, sel);
    let used = key_inner(text, sel, k, keys, clip, rules);
    if !before.same_text(&Snap::new(text, sel)) {
        sel.remember(before, false);
    }
    sel.typing = false;
    used
}

fn key_inner<T: Unit>(
    text: &mut Vec<T>,
    sel: &mut Sel,
    k: K,
    keys: Keys,
    clip: &mut Clip<T>,
    rules: &Rules<T>,
) -> bool {
    let mac = cfg!(target_os = "macos");
    sel.cursor = sel.cursor.min(text.len());
    if keys.ctrl && k == K::A {
        sel.set(text.len(), Some(0));
        return true;
    }
    // Copy, cut and paste: Ctrl+C / X / V, and the older Ctrl+Insert,
    // Shift+Delete and Shift+Insert.
    let plain_shift = keys.shift && !keys.ctrl;
    let copy = (keys.ctrl && k == K::C) || (keys.ctrl && !keys.shift && k == K::INSERT);
    let cut = (keys.ctrl && k == K::X) || (plain_shift && k == K::DELETE);
    let paste = (keys.ctrl && k == K::V) || (plain_shift && k == K::INSERT);
    if copy || cut {
        if let Some((lo, hi)) = sel.range() {
            clip.copied = Some(text[lo..hi].to_vec());
            if cut {
                delete_selection(text, sel);
            }
        }
        return true;
    }
    if paste {
        if let Some(codes) = clip.paste.take() {
            insert_inner(text, sel, &codes, rules);
        }
        return true;
    }
    // By words: Ctrl on Windows and Linux, Option on a Mac (where Cmd
    // goes to the ends of the line).
    let by_word = if mac { keys.option } else { keys.ctrl };
    let to_end = mac && keys.ctrl;
    let (cursor, len) = (sel.cursor, text.len());
    let target = match k {
        K::LEFT if to_end => 0,
        K::RIGHT if to_end => len,
        K::LEFT if by_word => word_left(text, cursor),
        K::RIGHT if by_word => word_right(text, cursor),
        K::LEFT => cursor.saturating_sub(1),
        K::RIGHT => (cursor + 1).min(len),
        K::HOME => 0,
        K::END => len,
        K::BACKSPACE | K::DELETE => {
            if delete_selection(text, sel) {
                return true;
            }
            let (lo, hi) = match (k, by_word) {
                (K::BACKSPACE, true) => (word_left(text, cursor), cursor),
                (K::BACKSPACE, false) => (cursor.saturating_sub(1), cursor),
                (_, true) => (cursor, word_right(text, cursor)),
                (_, false) => (cursor, (cursor + 1).min(len)),
            };
            text.drain(lo..hi);
            sel.set(lo, None);
            return true;
        }
        _ => return false,
    };
    let moving_by_arrow = matches!(k, K::LEFT | K::RIGHT) && !by_word && !to_end;
    match (keys.shift, sel.range()) {
        (true, _) => {
            sel.anchor.get_or_insert(cursor);
            sel.cursor = target;
        }
        // Left or Right with a selection just collapses it.
        (false, Some((lo, hi))) if moving_by_arrow => {
            sel.set(if k == K::LEFT { lo } else { hi }, None);
        }
        (false, _) => sel.set(target, None),
    }
    true
}

/// `key` for a box holding a `String` (`sel` counts characters).
pub fn key_string(
    text: &mut String,
    sel: &mut Sel,
    k: K,
    keys: Keys,
    clip: &mut Clip<char>,
    rules: &Rules<char>,
) -> bool {
    let mut v: Vec<char> = text.chars().collect();
    let used = key(&mut v, sel, k, keys, clip, rules);
    *text = v.into_iter().collect();
    used
}

/// `insert` for a box holding a `String`.
pub fn insert_string(text: &mut String, sel: &mut Sel, typed: &str, rules: &Rules<char>) {
    let mut v: Vec<char> = text.chars().collect();
    let codes: Vec<char> = typed.chars().collect();
    insert(&mut v, sel, &codes, rules);
    *text = v.into_iter().collect();
}

/// `click` for a box holding a `String`.
pub fn click_string(text: &str, sel: &mut Sel, at: usize, shift: bool, double: bool) {
    let v: Vec<char> = text.chars().collect();
    click(&v, sel, at, shift, double);
}

/// Draw the selection and cursor behind a box of text in the machine's
/// characters (`cell` pixels each, the text starting at `x`, `y`), and
/// give the pieces of text to draw over them, as (x, y, codes, colour).
/// The cursor is a block with the character under it reversed; a
/// selection is highlighted.
pub fn mark_glyphs(
    canvas: &mut Canvas<Window>,
    (x, y): (i32, i32),
    cell: i32,
    text: &[u8],
    sel: &Sel,
    focused: bool,
) -> Vec<(i32, i32, Vec<u8>, Color)> {
    let t = &THEME;
    let white = Color::RGB(0xFF, 0xFF, 0xFF);
    let at = |i: usize| x + i as i32 * cell;
    let cursor = sel.cursor.min(text.len());
    if focused && let Some((lo, hi)) = sel.range() {
        let hi = hi.min(text.len());
        let lo = lo.min(hi);
        canvas.set_draw_color(t.highlight);
        let _ = canvas.fill_rect(Rect::new(
            at(lo),
            y,
            ((hi - lo) as i32 * cell).max(1) as u32,
            cell as u32,
        ));
        return vec![
            (at(0), y, text[..lo].to_vec(), t.text),
            (at(lo), y, text[lo..hi].to_vec(), t.highlight_text),
            (at(hi), y, text[hi..].to_vec(), t.text),
        ];
    }
    let mut out = vec![(at(0), y, text.to_vec(), t.text)];
    if focused {
        canvas.set_draw_color(t.text);
        let _ = canvas.fill_rect(Rect::new(at(cursor), y, cell as u32, cell as u32));
        if let Some(&c) = text.get(cursor) {
            out.push((at(cursor), y, vec![c], white));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANY: Rules = Rules {
        filter: &|c| Some(c),
        max: 12,
    };

    fn run(text: &str, at: usize, steps: &[(K, Keys)]) -> (String, Sel, Clip) {
        let mut t = text.as_bytes().to_vec();
        let mut sel = Sel::at_end(at);
        let mut clip = Clip::default();
        for &(k, keys) in steps {
            key(&mut t, &mut sel, k, keys, &mut clip, &ANY);
        }
        (String::from_utf8(t).unwrap(), sel, clip)
    }

    const PLAIN: Keys = Keys {
        shift: false,
        ctrl: false,
        option: false,
    };
    const SHIFT: Keys = Keys {
        shift: true,
        ctrl: false,
        option: false,
    };
    // The "by word" modifier on every platform.
    #[cfg(not(target_os = "macos"))]
    const WORD: Keys = Keys {
        shift: false,
        ctrl: true,
        option: false,
    };
    #[cfg(target_os = "macos")]
    const WORD: Keys = Keys {
        shift: false,
        ctrl: false,
        option: true,
    };
    const CTRL: Keys = Keys {
        shift: false,
        ctrl: true,
        option: false,
    };

    #[test]
    fn shift_arrows_select_and_arrows_collapse() {
        let (_, sel, _) = run("ABCDEF", 3, &[(K::LEFT, SHIFT), (K::LEFT, SHIFT)]);
        assert_eq!(sel.range(), Some((1, 3)));
        let (_, sel, _) = run(
            "ABCDEF",
            3,
            &[(K::LEFT, SHIFT), (K::LEFT, SHIFT), (K::LEFT, PLAIN)],
        );
        assert_eq!((sel.cursor, sel.range()), (1, None));
        let (_, sel, _) = run(
            "ABCDEF",
            3,
            &[(K::LEFT, SHIFT), (K::LEFT, SHIFT), (K::RIGHT, PLAIN)],
        );
        assert_eq!((sel.cursor, sel.range()), (3, None));
    }

    #[test]
    fn words() {
        let (_, sel, _) = run("ONE TWO.THREE", 13, &[(K::LEFT, WORD)]);
        assert_eq!(sel.cursor, 8);
        let (_, sel, _) = run("ONE TWO.THREE", 13, &[(K::LEFT, WORD), (K::LEFT, WORD)]);
        assert_eq!(sel.cursor, 4);
        let (_, sel, _) = run("ONE TWO.THREE", 0, &[(K::RIGHT, WORD)]);
        assert_eq!(sel.cursor, 4);
        let (t, _, _) = run("ONE TWO", 7, &[(K::BACKSPACE, WORD)]);
        assert_eq!(t, "ONE ");
        let (t, _, _) = run("ONE TWO", 0, &[(K::DELETE, WORD)]);
        assert_eq!(t, "TWO");
    }

    #[test]
    fn clicks() {
        let mut sel = Sel::at_end(0);
        let text = b"ONE TWO.THREE";
        click(text, &mut sel, 5, false, false);
        assert_eq!((sel.cursor, sel.range()), (5, None));
        click(text, &mut sel, 11, true, false);
        assert_eq!(sel.range(), Some((5, 11)));
        click(text, &mut sel, 5, false, true);
        assert_eq!(sel.range(), Some((4, 7)));
        click(text, &mut sel, 7, false, true);
        assert_eq!(sel.range(), Some((7, 8)));
        assert_eq!(cell_at(25, 10, 8, 3), 2);
        assert_eq!(cell_at(500, 10, 8, 3), 3);
        assert_eq!(cell_at(-40, 10, 8, 3), 0);
        // A click past the end goes to the end.
        click(text, &mut sel, 99, false, false);
        assert_eq!((sel.cursor, sel.range()), (13, None));
        let edges = Edges::new(vec![(0, 10), (1, 18), (2, 26), (3, 34)]);
        assert_eq!(edges.at(25), Some(2));
        assert_eq!(edges.at(500), Some(3));
        assert_eq!(edges.at(-40), Some(0));
    }

    #[test]
    fn clipboard() {
        let mut t = b"ABCDEF".to_vec();
        let mut sel = Sel::at_end(6);
        let mut clip = Clip::default();
        key(&mut t, &mut sel, K::A, CTRL, &mut clip, &ANY);
        assert_eq!(sel.range(), Some((0, 6)));
        key(&mut t, &mut sel, K::C, CTRL, &mut clip, &ANY);
        assert_eq!(clip.copied.take(), Some(b"ABCDEF".to_vec()));
        key(&mut t, &mut sel, K::X, CTRL, &mut clip, &ANY);
        assert!(t.is_empty());
        assert_eq!(clip.copied.take(), Some(b"ABCDEF".to_vec()));
        clip.paste = Some(b"XYZ".to_vec());
        key(&mut t, &mut sel, K::V, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"XYZ");
        // Pasting over a selection, cut to fit.
        key(&mut t, &mut sel, K::A, CTRL, &mut clip, &ANY);
        clip.paste = Some(b"0123456789ABCDEF".to_vec());
        key(&mut t, &mut sel, K::V, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"0123456789AB");
    }

    #[test]
    fn shift_delete_cuts_and_shift_insert_pastes() {
        let mut t = b"ABCDEF".to_vec();
        let mut sel = Sel {
            cursor: 4,
            anchor: Some(2),
            ..Sel::default()
        };
        let mut clip = Clip::default();
        key(&mut t, &mut sel, K::DELETE, SHIFT, &mut clip, &ANY);
        assert_eq!(t, b"ABEF");
        assert_eq!(clip.copied.take(), Some(b"CD".to_vec()));
        clip.paste = Some(b"XY".to_vec());
        key(&mut t, &mut sel, K::INSERT, SHIFT, &mut clip, &ANY);
        assert_eq!(t, b"ABXYEF");
        key(&mut t, &mut sel, K::INSERT, CTRL, &mut clip, &ANY);
        assert!(clip.copied.is_none());
    }

    #[test]
    fn typing_replaces_the_selection_and_obeys_the_rules() {
        let digits = Rules {
            filter: &|c: u8| c.is_ascii_digit().then_some(c),
            max: 5,
        };
        let mut t = b"12345".to_vec();
        let mut sel = Sel {
            cursor: 4,
            anchor: Some(1),
            ..Sel::default()
        };
        insert(&mut t, &mut sel, b"a9b8", &digits);
        assert_eq!(t, b"1985");
        assert_eq!((sel.cursor, sel.range()), (3, None));
    }

    #[test]
    fn ctrl_z_undoes_and_ctrl_y_redoes() {
        let mut t: Vec<u8> = b"AB".to_vec();
        let mut sel = Sel::at_end(2);
        let mut clip = Clip::default();
        // Typing "CDE" is one step; Backspace another.
        for c in b"CDE" {
            insert(&mut t, &mut sel, &[*c], &ANY);
        }
        key(&mut t, &mut sel, K::BACKSPACE, PLAIN, &mut clip, &ANY);
        assert_eq!(t, b"ABCD");
        key(&mut t, &mut sel, K::Z, CTRL, &mut clip, &ANY);
        assert_eq!((t.as_slice(), sel.cursor), (&b"ABCDE"[..], 5));
        key(&mut t, &mut sel, K::Z, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"AB");
        key(&mut t, &mut sel, K::Z, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"AB", "nothing left to undo");
        key(&mut t, &mut sel, K::Y, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"ABCDE");
        let ctrl_shift = Keys {
            shift: true,
            ..CTRL
        };
        key(&mut t, &mut sel, K::Z, ctrl_shift, &mut clip, &ANY);
        assert_eq!(t, b"ABCD");
        // A new change forgets the redo list.
        insert(&mut t, &mut sel, b"X", &ANY);
        key(&mut t, &mut sel, K::Y, CTRL, &mut clip, &ANY);
        assert_eq!(t, b"ABCDX");
    }

    #[test]
    fn undo_restores_a_cut_selection() {
        let (mut t, mut sel, mut clip) = (b"HELLO".to_vec(), Sel::at_end(5), Clip::default());
        key(&mut t, &mut sel, K::A, CTRL, &mut clip, &ANY);
        key(&mut t, &mut sel, K::X, CTRL, &mut clip, &ANY);
        assert!(t.is_empty());
        key(&mut t, &mut sel, K::Z, CTRL, &mut clip, &ANY);
        assert_eq!((t.as_slice(), sel.range()), (&b"HELLO"[..], Some((0, 5))));
    }

    #[test]
    fn dragging_selects_from_the_click() {
        let t = b"ABCDEF";
        let mut sel = Sel::default();
        drag(t, &mut sel, 4);
        assert_eq!(sel.range(), None, "no click yet, so no drag");
        click(t, &mut sel, 1, false, false);
        drag(t, &mut sel, 4);
        assert_eq!(sel.range(), Some((1, 4)));
        drag(t, &mut sel, 0);
        assert_eq!(sel.range(), Some((0, 1)));
        sel.release();
        drag(t, &mut sel, 5);
        assert_eq!(sel.range(), Some((0, 1)));
    }
}
