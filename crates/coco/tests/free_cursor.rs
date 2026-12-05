//! The free cursor: moving into empty space adds nothing until typing.

use coco::{Coco, model::COCO_40};
use retro_core::{Document, EditAction, Editor, Layout, Pos, TabStops, WrapMode};

fn setup(lines: &[&str]) -> (Editor, Layout, Coco) {
    let m = Coco::new(&COCO_40);
    let doc = Document::from_lines(lines.iter().map(|l| l.as_bytes().to_vec()).collect(), true);
    let layout = Layout::new(WrapMode::Native, 80, 5, 40, 0);
    let mut e = Editor::new(doc, WrapMode::Native, TabStops::every(8, 0, 40, 0, 5));
    e.free_cursor = true;
    (e, layout, m)
}

fn press(e: &mut Editor, l: &Layout, m: &Coco, a: EditAction, n: usize) {
    for _ in 0..n {
        e.apply(a, l, m, false);
    }
}

#[test]
fn moving_adds_nothing_and_typing_pads() {
    let (mut e, l, m) = setup(&["HELLO", "", "AB"]);
    e.doc.set_cursor(Pos { line: 0, col: 5 });
    press(&mut e, &l, &m, EditAction::MoveRight, 15);
    assert_eq!(e.free_offset(), (0, 15));
    assert_eq!(e.doc.line(0), b"HELLO");
    // Down through the empty line and on: the column is kept.
    press(&mut e, &l, &m, EditAction::MoveDown, 2);
    assert_eq!(e.doc.cursor(), Pos { line: 2, col: 2 });
    assert_eq!(e.free_offset(), (0, 18));
    assert_eq!(e.doc.line_count(), 3);
    e.apply(EditAction::Insert(b'X'), &l, &m, false);
    assert_eq!(e.doc.line(2).len(), 21);
    assert_eq!(&e.doc.line(2)[..3], b"AB ");
    assert_eq!(e.doc.line(2)[20], b'X');
    // One undo takes back the padding and the letter.
    e.undo(&l);
    assert_eq!(e.doc.line(2), b"AB");
}

#[test]
fn below_the_last_line_makes_blank_lines() {
    let (mut e, l, m) = setup(&["A"]);
    press(&mut e, &l, &m, EditAction::MoveDown, 3);
    assert_eq!(e.free_offset(), (3, 0));
    assert_eq!(e.doc.line_count(), 1);
    press(&mut e, &l, &m, EditAction::MoveRight, 4);
    e.apply(EditAction::Insert(b'Z'), &l, &m, false);
    assert_eq!(e.doc.line_count(), 4);
    assert_eq!(e.doc.line(3).len(), 5);
    assert_eq!(e.doc.cursor(), Pos { line: 3, col: 5 });
}

#[test]
fn stops_at_the_screen_edge_then_wraps_on() {
    let (mut e, l, m) = setup(&["A", "B"]);
    e.doc.set_cursor(Pos { line: 0, col: 1 });
    press(&mut e, &l, &m, EditAction::MoveRight, 38);
    assert_eq!(e.free_offset(), (0, 38));
    press(&mut e, &l, &m, EditAction::MoveRight, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 1, col: 0 });
    // Left goes to the real end of the line before, not back to the old
    // empty-space spot.
    press(&mut e, &l, &m, EditAction::MoveLeft, 1);
    assert_eq!(e.doc.cursor(), Pos { line: 0, col: 1 });
    assert_eq!(e.free_offset(), (0, 0));
}

#[test]
fn click_and_backspace() {
    let (mut e, l, m) = setup(&["AB"]);
    e.click_screen(&l, 0, 10, false);
    assert_eq!(e.free_offset(), (0, 8));
    press(&mut e, &l, &m, EditAction::Backspace, 3);
    assert_eq!(e.free_offset(), (0, 5));
    assert_eq!(e.doc.line(0), b"AB");
    // Off: clicks clamp to the text again.
    e.free_cursor = false;
    e.click_screen(&l, 0, 10, false);
    assert_eq!(e.free_offset(), (0, 0));
}
