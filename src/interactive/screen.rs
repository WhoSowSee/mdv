use super::app::App;
use super::browser::{BrowserSection, BrowserState, FilterState};
use crate::keymap::{BrowserAction, KeyLabelStyle, Keymap};
use crate::terminal::{AnsiStyle, HELP_DESCRIPTION_COLOR as BROWSER_HELP_LABEL, OutputStyle};
use crate::utils::{consume_escape_sequence, display_width, display_width_ansi};
use anyhow::{Context, Result};
use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{DisableBracketedPaste, EnableBracketedPaste};
use crossterm::style::{Color, ResetColor};
use crossterm::terminal::{
    BeginSynchronizedUpdate, Clear, ClearType, EndSynchronizedUpdate, EnterAlternateScreen,
    LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use crossterm::{Command, execute};
use std::io::{Stdout, Write, stdout};
use std::time::{Duration, SystemTime};
use unicode_width::UnicodeWidthChar;

const ELLIPSIS: &str = "…";
const BROWSER_ACCENT: Color = Color::Rgb {
    r: 126,
    g: 156,
    b: 216,
};
const BROWSER_SELECTED_DATE: Color = Color::Rgb {
    r: 92,
    g: 107,
    b: 135,
};
const BROWSER_FILTER_INPUT: Color = Color::Rgb {
    r: 184,
    g: 197,
    b: 223,
};
const BROWSER_LOGO_FOREGROUND: Color = Color::Rgb {
    r: 31,
    g: 35,
    b: 53,
};
const BROWSER_HELP_KEY: Color = Color::Rgb {
    r: 97,
    g: 97,
    b: 97,
};
const BROWSER_HELP_SEPARATOR: Color = Color::Rgb {
    r: 60,
    g: 60,
    b: 60,
};

#[derive(Clone, Copy)]
enum HelpKeys {
    Action(BrowserAction),
    Pair(BrowserAction, BrowserAction),
    Fixed(&'static str),
}

type HelpEntry = (HelpKeys, &'static str);

const BROWSER_MINI_HELP: &[HelpEntry] = &[
    (
        HelpKeys::Pair(BrowserAction::PageBack, BrowserAction::PageForward),
        "page",
    ),
    (HelpKeys::Action(BrowserAction::Filter), "find"),
    (
        HelpKeys::Action(BrowserAction::ToggleIgnored),
        "show ignored",
    ),
    (HelpKeys::Action(BrowserAction::Refresh), "refresh"),
    (HelpKeys::Action(BrowserAction::Edit), "edit"),
    (HelpKeys::Action(BrowserAction::Quit), "quit"),
    (HelpKeys::Action(BrowserAction::ToggleHelp), "more"),
];
const BROWSER_FILTERED_MINI_HELP: &[HelpEntry] = &[
    (HelpKeys::Action(BrowserAction::NextSection), "section"),
    (HelpKeys::Action(BrowserAction::Filter), "edit search"),
    (HelpKeys::Fixed("esc"), "clear filter"),
    (
        HelpKeys::Action(BrowserAction::ToggleIgnored),
        "show ignored",
    ),
    (HelpKeys::Action(BrowserAction::Refresh), "refresh"),
    (HelpKeys::Action(BrowserAction::Edit), "edit"),
    (HelpKeys::Action(BrowserAction::Quit), "quit"),
    (HelpKeys::Action(BrowserAction::ToggleHelp), "more"),
];
const BROWSER_FULL_HELP_ROWS: [[Option<HelpEntry>; 4]; 4] = [
    [
        Some((HelpKeys::Action(BrowserAction::Open), "open")),
        Some((HelpKeys::Action(BrowserAction::Filter), "find")),
        Some((HelpKeys::Action(BrowserAction::Edit), "edit")),
        Some((HelpKeys::Action(BrowserAction::Refresh), "refresh")),
    ],
    [
        Some((
            HelpKeys::Pair(BrowserAction::Down, BrowserAction::Up),
            "choose",
        )),
        Some((HelpKeys::Fixed("esc"), "clear")),
        Some((HelpKeys::Action(BrowserAction::ShowErrors), "errors")),
        Some((HelpKeys::Action(BrowserAction::Quit), "quit")),
    ],
    [
        Some((
            HelpKeys::Pair(BrowserAction::PageBack, BrowserAction::PageForward),
            "page",
        )),
        Some((HelpKeys::Action(BrowserAction::NextSection), "section")),
        Some((HelpKeys::Action(BrowserAction::ToggleHelp), "close help")),
        None,
    ],
    [
        Some((HelpKeys::Action(BrowserAction::First), "first")),
        Some((HelpKeys::Action(BrowserAction::Last), "last")),
        Some((
            HelpKeys::Action(BrowserAction::ToggleIgnored),
            "show ignored",
        )),
        None,
    ],
];

mod draw;
mod frame;
mod header;
mod help;
mod session;
mod style;
mod time;

pub(super) use session::TerminalSession;

use draw::*;
use frame::*;
use header::*;
use help::*;
#[cfg(test)]
use session::{write_pager_pause, write_pager_resume};
use style::*;
use time::*;
#[cfg(test)]
mod tests;
