//! The CoCo's keyboard as the editor types it.
//!
//! Typing follows the PC keyboard: the characters the PC key gives, as
//! ASCII. CTRL (the machine's CTRL: right Ctrl, so the left Ctrl keeps
//! the editor's shortcuts) types the 32-column screen's graphics blocks:
//! CTRL+0 cycles the colour, and the keys Q W E R T Y, A S D F G and Z X C
//! V B (the CoCo's own 16 keys from Q to B) type the 16 blocks in it, the
//! empty block on Q. CTRL+- types 127 (the underscore) and CTRL+6 the caret (96).

use retro_core::{AttrChange, EditAction, Key, KeyInput, KeyboardRules};

use crate::model::Model;
use crate::palette::VDG_NAMES;

/// The keys that type the blocks: block `n` is the `n`th, its pattern
/// the bits lower right (1), lower left (2), upper right (4), upper left
/// (8).
pub const BLOCK_KEYS: [char; 16] = [
    'q', 'w', 'e', 'r', 't', 'y', 'a', 's', 'd', 'f', 'g', 'z', 'x', 'c', 'v', 'b',
];

/// The status bar's word for each graphics colour.
const GFX: [&str; 8] = [
    "GFX GRN", "GFX YEL", "GFX BLU", "GFX RED", "GFX WHT", "GFX CYN", "GFX MAG", "GFX ORG",
];

#[derive(Debug, Clone)]
pub struct CocoKeyboard {
    model: &'static Model,
    /// The graphics colour (an index into [`VDG_NAMES`]).
    colour: u8,
}

impl CocoKeyboard {
    pub fn new(model: &'static Model) -> Self {
        Self { model, colour: 0 }
    }

    /// The graphics colour new blocks are typed in.
    pub fn colour(&self) -> u8 {
        self.colour
    }

    /// The code of block `pattern` (0-15) in colour `colour` (0-7).
    pub fn block_code(colour: u8, pattern: u8) -> u8 {
        0x80 | (colour & 7) << 4 | (pattern & 15)
    }

    pub fn handle(&mut self, input: KeyInput) -> EditAction {
        let KeyInput { key, mods } = input;
        let _ = VDG_NAMES;
        match key {
            Key::Char(c) if (' '..='~').contains(&c) => EditAction::Insert(c as u8),
            // 40 and 80 columns: the right Alt sets the attribute. 1-8 are
            // the foreground colours (with Shift the background), U and F
            // underline and flash, 0 clears them.
            Key::Alt(c) if !self.model.vdg => match c {
                '1'..='8' if mods.shift => EditAction::Attr(AttrChange::Background(c as u8 - b'1')),
                '1'..='8' => EditAction::Attr(AttrChange::Foreground(c as u8 - b'1')),
                'u' | 'U' => EditAction::Attr(AttrChange::ToggleUnderline),
                'f' | 'F' => EditAction::Attr(AttrChange::ToggleFlash),
                '0' => EditAction::Attr(AttrChange::Reset),
                _ => EditAction::None,
            },
            // An accented letter the keyboard can type: the CoCo's own, or
            // the nearest ASCII character.
            Key::Char(c) => {
                crate::chars::code_for_unicode(c).map_or(EditAction::None, EditAction::Insert)
            }
            Key::Function(_) | Key::Escape | Key::Alt(_) => EditAction::None,
            // Right Ctrl+- and +6 type the codes no PC key does: 127, the
            // CoCo 3's underscore (a bar at the bottom of the cell), and
            // 96, the caret. (94 and 95, the up and left arrows, are the
            // PC's ^ and _.)
            Key::Control('-') => EditAction::Insert(127),
            Key::Control('6') => EditAction::Insert(96),
            Key::Control('0') if self.model.vdg => {
                self.colour = (self.colour + 1) % 8;
                EditAction::None
            }
            Key::Control(c) if self.model.vdg => BLOCK_KEYS
                .iter()
                .position(|&k| k == c)
                .map_or(EditAction::None, |n| {
                    EditAction::Insert(Self::block_code(self.colour, n as u8))
                }),
            Key::Control(_) => EditAction::None,
            Key::Up => EditAction::MoveUp,
            Key::Down => EditAction::MoveDown,
            Key::Left => EditAction::MoveLeft,
            Key::Right => EditAction::MoveRight,
            Key::Home => EditAction::LineStart,
            Key::End => EditAction::LineEnd,
            Key::PageUp => EditAction::PageUp,
            Key::PageDown => EditAction::PageDown,
            Key::Enter => EditAction::NewLine,
            Key::Backspace if mods.shift => EditAction::DeleteLine,
            Key::Backspace => EditAction::Backspace,
            Key::Delete if mods.shift => EditAction::DeleteLine,
            Key::Delete => EditAction::DeleteForward,
            Key::Insert if mods.shift => EditAction::InsertLine,
            Key::Insert => EditAction::ToggleOverwrite,
            Key::Tab if mods.shift => EditAction::SetTabStop,
            Key::Tab => EditAction::NextTabStop,
        }
    }
}

impl KeyboardRules for CocoKeyboard {
    fn handle(&mut self, input: KeyInput) -> EditAction {
        CocoKeyboard::handle(self, input)
    }

    fn indicators(&self) -> Vec<&'static str> {
        if self.model.vdg {
            vec![GFX[usize::from(self.colour)]]
        } else {
            Vec::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{COCO_32, COCO_40};
    use retro_core::Key::*;
    use retro_core::{KeyInput, Mods};

    fn ctrl(k: &mut CocoKeyboard, key: Key) -> EditAction {
        k.handle(KeyInput {
            key,
            mods: Mods {
                control: true,
                ..Mods::default()
            },
        })
    }

    #[test]
    fn typing_is_ascii() {
        let mut k = CocoKeyboard::new(&COCO_32);
        assert_eq!(
            k.handle(KeyInput::plain(Char('a'))),
            EditAction::Insert(b'a')
        );
        assert_eq!(
            k.handle(KeyInput::plain(Char('~'))),
            EditAction::Insert(b'~')
        );
        // The CoCo 3's accented characters are bytes $80-$9F; letters it
        // lacks become the nearest ASCII; what has no match types nothing.
        assert_eq!(
            k.handle(KeyInput::plain(Char('é'))),
            EditAction::Insert(0x82)
        );
        assert_eq!(
            k.handle(KeyInput::plain(Char('ñ'))),
            EditAction::Insert(b'n')
        );
        assert_eq!(k.handle(KeyInput::plain(Char('€'))), EditAction::None);
        assert_eq!(k.handle(KeyInput::plain(Enter)), EditAction::NewLine);
    }

    #[test]
    fn control_keys_type_blocks_in_the_current_colour() {
        let mut k = CocoKeyboard::new(&COCO_32);
        // Green: Q is the empty block ($80), B the full one ($8F).
        assert_eq!(ctrl(&mut k, Control('q')), EditAction::Insert(0x80));
        assert_eq!(ctrl(&mut k, Control('b')), EditAction::Insert(0x8F));
        assert_eq!(ctrl(&mut k, Control('y')), EditAction::Insert(0x85));
        // CTRL+0: yellow.
        assert_eq!(ctrl(&mut k, Control('0')), EditAction::None);
        assert_eq!(k.indicators(), vec!["GFX YEL"]);
        assert_eq!(ctrl(&mut k, Control('b')), EditAction::Insert(0x9F));
        for _ in 0..6 {
            ctrl(&mut k, Control('0'));
        }
        assert_eq!(k.indicators(), vec!["GFX ORG"]);
        assert_eq!(ctrl(&mut k, Control('b')), EditAction::Insert(0xFF));
        // Orange comes back round to green.
        ctrl(&mut k, Control('0'));
        assert_eq!(k.colour(), 0);
    }

    #[test]
    fn the_sixteen_keys_make_sixteen_blocks() {
        let mut k = CocoKeyboard::new(&COCO_32);
        let codes: Vec<EditAction> = BLOCK_KEYS
            .iter()
            .map(|&c| ctrl(&mut k, Control(c)))
            .collect();
        for (n, a) in codes.iter().enumerate() {
            assert_eq!(*a, EditAction::Insert(0x80 + n as u8));
        }
    }

    #[test]
    fn control_minus_and_6_type_127_and_96() {
        for model in [&COCO_32, &COCO_40] {
            let mut k = CocoKeyboard::new(model);
            assert_eq!(ctrl(&mut k, Control('-')), EditAction::Insert(127));
            assert_eq!(ctrl(&mut k, Control('6')), EditAction::Insert(96));
            // The PC's ^ and _ type 94 and 95 as they always did.
            assert_eq!(k.handle(KeyInput::plain(Char('^'))), EditAction::Insert(94));
            assert_eq!(k.handle(KeyInput::plain(Char('_'))), EditAction::Insert(95));
        }
    }

    #[test]
    fn no_graphics_in_the_text_screens() {
        let mut k = CocoKeyboard::new(&COCO_40);
        assert_eq!(ctrl(&mut k, Control('b')), EditAction::None);
        assert!(k.indicators().is_empty());
    }

    #[test]
    fn right_alt_sets_attributes_in_40_columns_only() {
        let alt = |c, shift| KeyInput {
            key: Alt(c),
            mods: Mods {
                shift,
                attr_key: true,
                ..Mods::default()
            },
        };
        let mut k = CocoKeyboard::new(&COCO_40);
        assert_eq!(
            k.handle(alt('1', false)),
            EditAction::Attr(AttrChange::Foreground(0))
        );
        assert_eq!(
            k.handle(alt('3', true)),
            EditAction::Attr(AttrChange::Background(2))
        );
        assert_eq!(
            k.handle(alt('u', false)),
            EditAction::Attr(AttrChange::ToggleUnderline)
        );
        let mut k = CocoKeyboard::new(&COCO_32);
        assert_eq!(k.handle(alt('1', false)), EditAction::None);
    }
}
