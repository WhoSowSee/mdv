use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct KeyChord {
    code: KeyCode,
    modifiers: KeyModifiers,
}

#[derive(Clone, Copy)]
pub(crate) enum KeyLabelStyle {
    Lower,
    Title,
}

impl KeyChord {
    pub(super) const fn new(modifiers: KeyModifiers, code: KeyCode) -> Self {
        Self { code, modifiers }
    }

    pub(super) const fn key(code: KeyCode) -> Self {
        Self::new(KeyModifiers::NONE, code)
    }

    pub(crate) const fn char(character: char) -> Self {
        Self::key(KeyCode::Char(character))
    }

    pub(crate) const fn ctrl(character: char) -> Self {
        Self::new(KeyModifiers::CONTROL, KeyCode::Char(character))
    }

    pub(super) const fn code(self) -> KeyCode {
        self.code
    }

    pub(crate) fn has_command_modifier(self) -> bool {
        self.modifiers
            .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
    }

    pub(super) fn label(self, style: KeyLabelStyle) -> String {
        self.modifier_label(style) + &self.code_label()
    }

    fn modifier_label(self, style: KeyLabelStyle) -> String {
        [
            (KeyModifiers::CONTROL, "ctrl+", "Ctrl+"),
            (KeyModifiers::ALT, "alt+", "Alt+"),
            (KeyModifiers::SHIFT, "shift+", "Shift+"),
        ]
        .into_iter()
        .filter(|(modifier, _, _)| self.modifiers.contains(*modifier))
        .map(|(_, lower, title)| match style {
            KeyLabelStyle::Lower => lower,
            KeyLabelStyle::Title => title,
        })
        .collect()
    }

    fn code_label(self) -> String {
        match self.code {
            KeyCode::Up => "↑".to_owned(),
            KeyCode::Down => "↓".to_owned(),
            KeyCode::Left => "←".to_owned(),
            KeyCode::Right => "→".to_owned(),
            KeyCode::PageUp => "pgup".to_owned(),
            KeyCode::PageDown => "pgdn".to_owned(),
            KeyCode::Char(' ') => "space".to_owned(),
            KeyCode::Char(character) => character.to_string(),
            code => code.to_string().to_lowercase(),
        }
    }

    fn is_arrow(self) -> bool {
        matches!(
            self.code,
            KeyCode::Up | KeyCode::Down | KeyCode::Left | KeyCode::Right
        )
    }
}

impl From<KeyEvent> for KeyChord {
    fn from(event: KeyEvent) -> Self {
        let mut chord = Self::new(event.modifiers, event.code);
        match event.code {
            KeyCode::BackTab => {
                chord.code = KeyCode::Tab;
                chord.modifiers.insert(KeyModifiers::SHIFT);
            }
            // Caps Lock changes the reported letter without changing the shortcut.
            KeyCode::Char(character) if chord.has_command_modifier() => {
                chord.code = KeyCode::Char(character.to_lowercase().next().unwrap_or(character));
            }
            // Terminals disagree on reporting Shift alongside a character it already changed.
            KeyCode::Char(character) if character != ' ' => {
                if chord.modifiers.contains(KeyModifiers::SHIFT) {
                    chord.code =
                        KeyCode::Char(character.to_uppercase().next().unwrap_or(character));
                }
                chord.modifiers.remove(KeyModifiers::SHIFT);
            }
            _ => {}
        }
        chord
    }
}

pub(super) fn pair_label(first: KeyChord, second: KeyChord, style: KeyLabelStyle) -> String {
    let (first, second) = match (first.code, second.code) {
        (KeyCode::Down, KeyCode::Up) | (KeyCode::Right, KeyCode::Left) => (second, first),
        _ => (first, second),
    };
    let second = if first.is_arrow() && second.is_arrow() && first.modifiers == second.modifiers {
        second.code_label()
    } else {
        second.label(style)
    };
    format!("{}/{second}", first.label(style))
}
