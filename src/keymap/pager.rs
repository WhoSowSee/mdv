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
            name: "quit",
            action: PagerAction::Quit,
            shown: &[KeyChord::char('q')],
            hidden: &[],
        },
        DefaultBinding {
            name: "up",
            action: PagerAction::Up,
            shown: &[KeyChord::char('k'), KeyChord::key(KeyCode::Up)],
            hidden: &[],
        },
        DefaultBinding {
            name: "down",
            action: PagerAction::Down,
            shown: &[KeyChord::char('j'), KeyChord::key(KeyCode::Down)],
            hidden: &[KeyChord::char(' ')],
        },
        DefaultBinding {
            name: "advance",
            action: PagerAction::Advance,
            shown: &[KeyChord::key(KeyCode::Enter)],
            hidden: &[],
        },
        DefaultBinding {
            name: "page_up",
            action: PagerAction::PageUp,
            shown: &[KeyChord::char('b'), KeyChord::key(KeyCode::PageUp)],
            hidden: &[],
        },
        DefaultBinding {
            name: "page_down",
            action: PagerAction::PageDown,
            shown: &[KeyChord::char('f'), KeyChord::key(KeyCode::PageDown)],
            hidden: &[],
        },
        DefaultBinding {
            name: "half_page_up",
            action: PagerAction::HalfPageUp,
            shown: &[KeyChord::char('u')],
            hidden: &[KeyChord::ctrl('u')],
        },
        DefaultBinding {
            name: "half_page_down",
            action: PagerAction::HalfPageDown,
            shown: &[KeyChord::char('d')],
            hidden: &[KeyChord::ctrl('d')],
        },
        DefaultBinding {
            name: "top",
            action: PagerAction::Top,
            shown: &[KeyChord::char('g'), KeyChord::key(KeyCode::Home)],
            hidden: &[],
        },
        DefaultBinding {
            name: "line_or_bottom",
            action: PagerAction::LineOrBottom,
            shown: &[KeyChord::char('G')],
            hidden: &[],
        },
        DefaultBinding {
            name: "bottom",
            action: PagerAction::Bottom,
            shown: &[KeyChord::key(KeyCode::End)],
            hidden: &[],
        },
        DefaultBinding {
            name: "scroll_left",
            action: PagerAction::ScrollLeft,
            shown: &[KeyChord::char('h'), KeyChord::key(KeyCode::Left)],
            hidden: &[],
        },
        DefaultBinding {
            name: "scroll_right",
            action: PagerAction::ScrollRight,
            shown: &[KeyChord::key(KeyCode::Right)],
            hidden: &[],
        },
        DefaultBinding {
            name: "toggle_wrapping",
            action: PagerAction::ToggleWrapping,
            shown: &[KeyChord::ctrl('h')],
            hidden: &[KeyChord::new(
                KeyModifiers::CONTROL.union(KeyModifiers::SHIFT),
                KeyCode::Char('h'),
            )],
        },
        DefaultBinding {
            name: "search_forward",
            action: PagerAction::SearchForward,
            shown: &[KeyChord::char('/')],
            hidden: &[KeyChord::ctrl('f'), KeyChord::ctrl('а')],
        },
        DefaultBinding {
            name: "search_backward",
            action: PagerAction::SearchBackward,
            shown: &[KeyChord::ctrl('r')],
            hidden: &[
                KeyChord::ctrl('к'),
                KeyChord::new(KeyModifiers::ALT, KeyCode::Char('/')),
            ],
        },
        DefaultBinding {
            name: "next_match",
            action: PagerAction::NextMatch,
            shown: &[KeyChord::char('n')],
            hidden: &[],
        },
        DefaultBinding {
            name: "previous_match",
            action: PagerAction::PreviousMatch,
            shown: &[KeyChord::char('N'), KeyChord::char('p')],
            hidden: &[],
        },
        DefaultBinding {
            name: "source_line",
            action: PagerAction::SourceLine,
            shown: &[KeyChord::char(':')],
            hidden: &[],
        },
        DefaultBinding {
            name: "line_numbers",
            action: PagerAction::LineNumbers,
            shown: &[KeyChord::char('l')],
            hidden: &[],
        },
        DefaultBinding {
            name: "copy",
            action: PagerAction::Copy,
            shown: &[KeyChord::char('c')],
            hidden: &[KeyChord::ctrl('c')],
        },
        DefaultBinding {
            name: "select_all",
            action: PagerAction::SelectAll,
            shown: &[KeyChord::ctrl('a')],
            hidden: &[],
        },
        DefaultBinding {
            name: "edit",
            action: PagerAction::Edit,
            shown: &[KeyChord::char('e')],
            hidden: &[
                KeyChord::char('E'),
                KeyChord::char('у'),
                KeyChord::char('У'),
            ],
        },
        DefaultBinding {
            name: "reload",
            action: PagerAction::Reload,
            shown: &[KeyChord::char('r')],
            hidden: &[],
        },
        DefaultBinding {
            name: "toggle_help",
            action: PagerAction::ToggleHelp,
            shown: &[KeyChord::char('?')],
            hidden: &[],
        },
        DefaultBinding {
            name: "toggle_toc",
            action: PagerAction::ToggleToc,
            shown: &[KeyChord::char('t')],
            hidden: &[],
        },
        DefaultBinding {
            name: "toc_next_section",
            action: PagerAction::TocNextSection,
            shown: &[
                KeyChord::new(KeyModifiers::SHIFT, KeyCode::Down),
                KeyChord::char('J'),
            ],
            hidden: &[],
        },
        DefaultBinding {
            name: "toc_previous_section",
            action: PagerAction::TocPreviousSection,
            shown: &[
                KeyChord::new(KeyModifiers::SHIFT, KeyCode::Up),
                KeyChord::char('K'),
            ],
            hidden: &[],
        },
        DefaultBinding {
            name: "toc_next_entry",
            action: PagerAction::TocNextEntry,
            shown: &[KeyChord::new(KeyModifiers::ALT, KeyCode::Down)],
            hidden: &[],
        },
        DefaultBinding {
            name: "toc_previous_entry",
            action: PagerAction::TocPreviousEntry,
            shown: &[KeyChord::new(KeyModifiers::ALT, KeyCode::Up)],
            hidden: &[],
        },
        DefaultBinding {
            name: "toc_scroll_down",
            action: PagerAction::TocScrollDown,
            shown: &[
                KeyChord::new(KeyModifiers::ALT.union(KeyModifiers::SHIFT), KeyCode::Down),
                KeyChord::char('D'),
            ],
            hidden: &[],
        },
        DefaultBinding {
            name: "toc_scroll_up",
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
