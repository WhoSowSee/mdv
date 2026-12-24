use super::{DefaultBinding, KeyAction, KeyChord};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PagerAction {
    Quit,
    Up,
    Down,
    Advance,
    PageUp,
    PageDown,
    HalfPageUp,
    HalfPageDown,
    Top,
    LineOrBottom,
    Bottom,
    ScrollLeft,
    ScrollRight,
    ToggleWrapping,
    SearchForward,
    SearchBackward,
    NextMatch,
    PreviousMatch,
    SourceLine,
    LineNumbers,
    Copy,
    SelectAll,
    Edit,
    Reload,
    ToggleHelp,
    ToggleToc,
    TocNextSection,
    TocPreviousSection,
    TocNextEntry,
    TocPreviousEntry,
    TocScrollDown,
    TocScrollUp,
}

impl PagerAction {
    pub(crate) fn native_key(self) -> Option<KeyEvent> {
        let (modifiers, code) = match self {
            Self::Quit => (KeyModifiers::NONE, KeyCode::Char('q')),
            Self::Up => (KeyModifiers::NONE, KeyCode::Up),
            Self::Down => (KeyModifiers::NONE, KeyCode::Down),
            Self::Advance => (KeyModifiers::NONE, KeyCode::Enter),
            Self::PageUp => (KeyModifiers::NONE, KeyCode::PageUp),
            Self::PageDown => (KeyModifiers::NONE, KeyCode::PageDown),
            Self::HalfPageUp => (KeyModifiers::NONE, KeyCode::Char('u')),
            Self::HalfPageDown => (KeyModifiers::NONE, KeyCode::Char('d')),
            Self::Top => (KeyModifiers::NONE, KeyCode::Home),
            Self::LineOrBottom => (KeyModifiers::NONE, KeyCode::Char('G')),
            Self::Bottom => (KeyModifiers::NONE, KeyCode::End),
            Self::ScrollLeft => (KeyModifiers::NONE, KeyCode::Left),
            Self::ScrollRight => (KeyModifiers::NONE, KeyCode::Right),
            Self::ToggleWrapping => (KeyModifiers::CONTROL, KeyCode::Char('h')),
            Self::SearchForward => (KeyModifiers::NONE, KeyCode::Char('/')),
            Self::SearchBackward => (KeyModifiers::NONE, KeyCode::Char('?')),
            Self::NextMatch => (KeyModifiers::NONE, KeyCode::Char('n')),
            Self::PreviousMatch => (KeyModifiers::NONE, KeyCode::Char('p')),
            Self::SourceLine => (KeyModifiers::NONE, KeyCode::Char(':')),
            Self::SelectAll => (KeyModifiers::CONTROL, KeyCode::Char('a')),
            Self::ToggleToc => (KeyModifiers::NONE, KeyCode::Char('t')),
            Self::TocNextSection => (KeyModifiers::NONE, KeyCode::Char('J')),
            Self::TocPreviousSection => (KeyModifiers::NONE, KeyCode::Char('K')),
            Self::TocNextEntry => (KeyModifiers::ALT, KeyCode::Down),
            Self::TocPreviousEntry => (KeyModifiers::ALT, KeyCode::Up),
            Self::TocScrollDown => (KeyModifiers::NONE, KeyCode::Char('D')),
            Self::TocScrollUp => (KeyModifiers::NONE, KeyCode::Char('U')),
            Self::LineNumbers | Self::Copy | Self::Edit | Self::Reload | Self::ToggleHelp => {
                return None;
            }
        };
        Some(KeyEvent::new(code, modifiers))
    }

    pub(crate) fn controls_toc(self) -> bool {
        matches!(
            self,
            Self::ToggleToc
                | Self::TocNextSection
                | Self::TocPreviousSection
                | Self::TocNextEntry
                | Self::TocPreviousEntry
                | Self::TocScrollDown
                | Self::TocScrollUp
        )
    }
}

impl KeyAction for PagerAction {
    const DEFAULTS: &'static [DefaultBinding<Self>] = &[
        DefaultBinding {
            action: PagerAction::Quit,
            shown: &[KeyChord::char('q')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::Up,
            shown: &[KeyChord::char('k'), KeyChord::key(KeyCode::Up)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::Down,
            shown: &[KeyChord::char('j'), KeyChord::key(KeyCode::Down)],
            hidden: &[KeyChord::char(' ')],
        },
        DefaultBinding {
            action: PagerAction::Advance,
            shown: &[KeyChord::key(KeyCode::Enter)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::PageUp,
            shown: &[KeyChord::char('b'), KeyChord::key(KeyCode::PageUp)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::PageDown,
            shown: &[KeyChord::char('f'), KeyChord::key(KeyCode::PageDown)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::HalfPageUp,
            shown: &[KeyChord::char('u')],
            hidden: &[KeyChord::ctrl('u')],
        },
        DefaultBinding {
            action: PagerAction::HalfPageDown,
            shown: &[KeyChord::char('d')],
            hidden: &[KeyChord::ctrl('d')],
        },
        DefaultBinding {
            action: PagerAction::Top,
            shown: &[KeyChord::char('g'), KeyChord::key(KeyCode::Home)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::LineOrBottom,
            shown: &[KeyChord::char('G')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::Bottom,
            shown: &[KeyChord::key(KeyCode::End)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::ScrollLeft,
            shown: &[KeyChord::char('h'), KeyChord::key(KeyCode::Left)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::ScrollRight,
            shown: &[KeyChord::key(KeyCode::Right)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::ToggleWrapping,
            shown: &[KeyChord::ctrl('h')],
            hidden: &[KeyChord::new(
                KeyModifiers::CONTROL.union(KeyModifiers::SHIFT),
                KeyCode::Char('h'),
            )],
        },
        DefaultBinding {
            action: PagerAction::SearchForward,
            shown: &[KeyChord::char('/')],
            hidden: &[KeyChord::ctrl('f'), KeyChord::ctrl('а')],
        },
        DefaultBinding {
            action: PagerAction::SearchBackward,
            shown: &[KeyChord::ctrl('r')],
            hidden: &[
                KeyChord::ctrl('к'),
                KeyChord::new(KeyModifiers::ALT, KeyCode::Char('/')),
            ],
        },
        DefaultBinding {
            action: PagerAction::NextMatch,
            shown: &[KeyChord::char('n')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::PreviousMatch,
            shown: &[KeyChord::char('N'), KeyChord::char('p')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::SourceLine,
            shown: &[KeyChord::char(':')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::LineNumbers,
            shown: &[KeyChord::char('l')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::Copy,
            shown: &[KeyChord::char('c')],
            hidden: &[KeyChord::ctrl('c')],
        },
        DefaultBinding {
            action: PagerAction::SelectAll,
            shown: &[KeyChord::ctrl('a')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::Edit,
            shown: &[KeyChord::char('e')],
            hidden: &[
                KeyChord::char('E'),
                KeyChord::char('у'),
                KeyChord::char('У'),
            ],
        },
        DefaultBinding {
            action: PagerAction::Reload,
            shown: &[KeyChord::char('r')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::ToggleHelp,
            shown: &[KeyChord::char('?')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::ToggleToc,
            shown: &[KeyChord::char('t')],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::TocNextSection,
            shown: &[
                KeyChord::new(KeyModifiers::SHIFT, KeyCode::Down),
                KeyChord::char('J'),
            ],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::TocPreviousSection,
            shown: &[
                KeyChord::new(KeyModifiers::SHIFT, KeyCode::Up),
                KeyChord::char('K'),
            ],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::TocNextEntry,
            shown: &[KeyChord::new(KeyModifiers::ALT, KeyCode::Down)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::TocPreviousEntry,
            shown: &[KeyChord::new(KeyModifiers::ALT, KeyCode::Up)],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::TocScrollDown,
            shown: &[
                KeyChord::new(KeyModifiers::ALT.union(KeyModifiers::SHIFT), KeyCode::Down),
                KeyChord::char('D'),
            ],
            hidden: &[],
        },
        DefaultBinding {
            action: PagerAction::TocScrollUp,
            shown: &[
                KeyChord::new(KeyModifiers::ALT.union(KeyModifiers::SHIFT), KeyCode::Up),
                KeyChord::char('U'),
            ],
            hidden: &[],
        },
    ];

    fn is_reserved(chord: KeyChord) -> bool {
        // Digits form the numeric prefix and select sections of the open table of contents.
        chord.code() == KeyCode::Esc
            || matches!(chord.code(), KeyCode::Char('0'..='9')) && !chord.has_command_modifier()
    }
}
