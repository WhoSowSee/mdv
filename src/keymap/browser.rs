use super::{DefaultBinding, KeyAction, KeyChord};
use crossterm::event::{KeyCode, KeyModifiers};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BrowserAction {
    Open,
    Edit,
    Refresh,
    ToggleIgnored,
    Filter,
    Up,
    Down,
    First,
    Last,
    PageBack,
    PageForward,
    NextSection,
    ShowErrors,
    ToggleHelp,
    Quit,
    Suspend,
}

impl KeyAction for BrowserAction {
    const DEFAULTS: &'static [DefaultBinding<Self>] = &[
        DefaultBinding {
            name: "open",
            action: BrowserAction::Open,
            shown: &[KeyChord::key(KeyCode::Enter)],
            hidden: &[],
        },
        DefaultBinding {
            name: "edit",
            action: BrowserAction::Edit,
            shown: &[KeyChord::char('e')],
            hidden: &[
                KeyChord::char('E'),
                KeyChord::char('у'),
                KeyChord::char('У'),
            ],
        },
        DefaultBinding {
            name: "refresh",
            action: BrowserAction::Refresh,
            shown: &[KeyChord::char('r')],
            hidden: &[],
        },
        DefaultBinding {
            name: "toggle_ignored",
            action: BrowserAction::ToggleIgnored,
            shown: &[KeyChord::char('.')],
            hidden: &[],
        },
        DefaultBinding {
            name: "filter",
            action: BrowserAction::Filter,
            shown: &[KeyChord::char('/')],
            hidden: &[KeyChord::ctrl('f')],
        },
        DefaultBinding {
            name: "up",
            action: BrowserAction::Up,
            shown: &[KeyChord::char('k'), KeyChord::key(KeyCode::Up)],
            hidden: &[KeyChord::ctrl('k')],
        },
        DefaultBinding {
            name: "down",
            action: BrowserAction::Down,
            shown: &[KeyChord::char('j'), KeyChord::key(KeyCode::Down)],
            hidden: &[KeyChord::ctrl('j')],
        },
        DefaultBinding {
            name: "first",
            action: BrowserAction::First,
            shown: &[KeyChord::char('g'), KeyChord::key(KeyCode::Home)],
            hidden: &[],
        },
        DefaultBinding {
            name: "last",
            action: BrowserAction::Last,
            shown: &[KeyChord::char('G'), KeyChord::key(KeyCode::End)],
            hidden: &[],
        },
        DefaultBinding {
            name: "page_back",
            action: BrowserAction::PageBack,
            shown: &[KeyChord::char('h'), KeyChord::key(KeyCode::Left)],
            hidden: &[
                KeyChord::char('b'),
                KeyChord::char('u'),
                KeyChord::ctrl('u'),
                KeyChord::key(KeyCode::PageUp),
            ],
        },
        DefaultBinding {
            name: "page_forward",
            action: BrowserAction::PageForward,
            shown: &[KeyChord::char('l'), KeyChord::key(KeyCode::Right)],
            hidden: &[
                KeyChord::char('f'),
                KeyChord::char('d'),
                KeyChord::ctrl('d'),
                KeyChord::key(KeyCode::PageDown),
            ],
        },
        DefaultBinding {
            name: "next_section",
            action: BrowserAction::NextSection,
            shown: &[KeyChord::key(KeyCode::Tab)],
            hidden: &[
                KeyChord::new(KeyModifiers::SHIFT, KeyCode::Tab),
                KeyChord::char('L'),
                KeyChord::char('H'),
            ],
        },
        DefaultBinding {
            name: "show_errors",
            action: BrowserAction::ShowErrors,
            shown: &[KeyChord::char('!')],
            hidden: &[],
        },
        DefaultBinding {
            name: "toggle_help",
            action: BrowserAction::ToggleHelp,
            shown: &[KeyChord::char('?')],
            hidden: &[],
        },
        DefaultBinding {
            name: "quit",
            action: BrowserAction::Quit,
            shown: &[KeyChord::char('q')],
            hidden: &[],
        },
        DefaultBinding {
            name: "suspend",
            action: BrowserAction::Suspend,
            shown: &[KeyChord::ctrl('z')],
            hidden: &[],
        },
    ];

    fn is_reserved(chord: KeyChord) -> bool {
        chord.code() == KeyCode::Esc || chord == KeyChord::ctrl('c')
    }
}
