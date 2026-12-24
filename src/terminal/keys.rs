//! The bytes the keys typed become for the device, as xterm sends them: the keys that are not
//! text, with Shift, Alt and Ctrl; text typed and pasted.

use super::Modes;

/// A key that is not a character of text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Enter,
    Backspace,
    Tab,
    Escape,
    Up,
    Down,
    Right,
    Left,
    Home,
    End,
    Insert,
    Delete,
    PageUp,
    PageDown,
    /// F1 to F12.
    F(u8),
    /// A character with Ctrl or Alt held: Ctrl+C, Alt+F.
    Char(char),
}

/// The keys held with another.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub shift: bool,
    pub alt: bool,
    pub ctrl: bool,
}

impl Modifiers {
    /// How xterm numbers them in a sequence: 1 for none.
    fn number(self) -> u8 {
        1 + u8::from(self.shift) + 2 * u8::from(self.alt) + 4 * u8::from(self.ctrl)
    }
}

/// The control character Ctrl gives with a character, if any: Ctrl+C is 0x03.
fn control(c: char) -> Option<u8> {
    match c.to_ascii_lowercase() {
        c @ 'a'..='z' => Some(c as u8 - b'a' + 1),
        '@' | ' ' | '2' => Some(0x00),
        '[' | '3' => Some(0x1b),
        '\\' | '4' => Some(0x1c),
        ']' | '5' => Some(0x1d),
        '^' | '6' => Some(0x1e),
        '_' | '7' | '-' => Some(0x1f),
        '?' | '8' => Some(0x7f),
        _ => None,
    }
}

/// The last byte of what a cursor key sends: ESC [ A for Up.
fn cursor_end(key: Key) -> Option<u8> {
    match key {
        Key::Up => Some(b'A'),
        Key::Down => Some(b'B'),
        Key::Right => Some(b'C'),
        Key::Left => Some(b'D'),
        Key::Home => Some(b'H'),
        Key::End => Some(b'F'),
        _ => None,
    }
}

/// The number of a key of the editing pad, or of F5 to F12: ESC [ 3 ~ for Delete.
fn pad_code(key: Key) -> Option<u8> {
    match key {
        Key::Insert => Some(2),
        Key::Delete => Some(3),
        Key::PageUp => Some(5),
        Key::PageDown => Some(6),
        Key::F(n @ 5..=12) => Some([15, 17, 18, 19, 20, 21, 23, 24][usize::from(n - 5)]),
        _ => None,
    }
}

/// What a key sends to the device, as xterm sends it; nothing for a key it has no bytes for.
pub fn key(key: Key, modifiers: Modifiers, modes: Modes) -> Option<Vec<u8>> {
    let alt = |bytes: &[u8]| if modifiers.alt { [b"\x1b".as_slice(), bytes].concat() } else { bytes.to_vec() };
    let number = modifiers.number();
    // A cursor key: ESC [ A, ESC O A in the application mode, ESC [ 1 ; 5 A with Ctrl.
    let cursor = |end: u8, plain: u8| if number > 1 { format!("\x1b[1;{number}{}", end as char).into_bytes() } else { vec![0x1b, plain, end] };
    // A key of the editing pad: ESC [ 3 ~, ESC [ 3 ; 5 ~ with Ctrl.
    let tilde = |code: u8| if number > 1 { format!("\x1b[{code};{number}~").into_bytes() } else { format!("\x1b[{code}~").into_bytes() };
    if let Some(end) = cursor_end(key) {
        return Some(cursor(end, if modes.application_cursor { b'O' } else { b'[' }));
    }
    if let Some(code) = pad_code(key) {
        return Some(tilde(code));
    }
    Some(match key {
        Key::Enter => alt(b"\r"),
        Key::Backspace if modifiers.ctrl => alt(b"\x08"),
        Key::Backspace => alt(b"\x7f"),
        Key::Tab if modifiers.shift => b"\x1b[Z".to_vec(),
        Key::Tab => alt(b"\t"),
        Key::Escape => alt(b"\x1b"),
        Key::F(n @ 1..=4) => cursor(b'P' + (n - 1), b'O'),
        Key::Char(c) if modifiers.ctrl => alt(&[control(c)?]),
        Key::Char(c) => alt(c.to_string().as_bytes()),
        _ => return None,
    })
}

/// Text typed: its bytes, after ESC when Alt is held.
pub fn typed(text: &str, alt: bool) -> Vec<u8> {
    let mut bytes = if alt { vec![0x1b] } else { Vec::new() };
    bytes.extend_from_slice(text.as_bytes());
    bytes
}

/// Text pasted: each line end as the Enter key sends it, and between ESC [ 200 ~ and ESC [ 201 ~
/// when the device asked for it, its end marker taken out of the text so that the text cannot end
/// the paste early.
pub fn pasted(text: &str, modes: Modes) -> Vec<u8> {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if modes.bracketed_paste {
        let text = text.replace("\x1b[201~", "");
        [b"\x1b[200~".as_slice(), text.as_bytes(), b"\x1b[201~"].concat()
    } else {
        text.into_bytes()
    }
}
