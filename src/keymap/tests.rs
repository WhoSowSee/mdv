use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[test]
fn chords_normalize_terminal_differences() {
    let event = |code, modifiers| KeyChord::from(KeyEvent::new(code, modifiers));
    let char = KeyCode::Char;
    let (none, shift, ctrl) = (
        KeyModifiers::NONE,
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
    );

    assert_eq!(event(char('g'), shift), event(char('G'), none));
    assert_eq!(event(char(':'), shift), event(char(':'), none));
    assert_eq!(event(char('A'), ctrl), event(char('a'), ctrl));
    assert_eq!(event(KeyCode::BackTab, shift), event(KeyCode::Tab, shift));
    assert_ne!(event(char('h'), ctrl | shift), event(char('h'), ctrl));
    assert_ne!(event(char(' '), shift), event(char(' '), none));
}
