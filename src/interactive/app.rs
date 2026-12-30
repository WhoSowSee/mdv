use super::browser::{BrowserState, FilterState};
use super::screen::BrowserStyles;
use crate::keymap::{BrowserAction, KeyChord, Keymap};
use anyhow::Result;
use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind};
use std::path::PathBuf;

pub(super) enum AppAction {
    None,
    Quit,
    OpenPager(PathBuf),
    OpenEditor(PathBuf),
    Suspend,
}

pub(super) struct App {
    pub(super) keymap: Keymap<BrowserAction>,
    pub(super) styles: BrowserStyles,
    pub(super) browser: BrowserState,
    pub(super) width: u16,
    pub(super) height: u16,
}

impl App {
    pub(super) fn new(
        root: PathBuf,
        keymap: Keymap<BrowserAction>,
        styles: BrowserStyles,
        width: u16,
        height: u16,
    ) -> Self {
        Self {
            keymap,
            styles,
            browser: BrowserState::new(root, height),
            width,
            height,
        }
    }

    pub(super) fn tick(&mut self) {
        self.browser.poll_discovery();
    }

    pub(super) fn is_loading(&self) -> bool {
        !self.browser.is_loaded()
    }

    pub(super) fn resize(&mut self, width: u16, height: u16) {
        self.width = width;
        self.height = height;
        self.browser.set_height(height);
    }

    pub(super) fn handle_key(&mut self, key: KeyEvent) -> AppAction {
        if !matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) {
            return AppAction::None;
        }
        let chord = KeyChord::from(key);
        if chord == KeyChord::ctrl('c') {
            return AppAction::Quit;
        }
        let action = self.keymap.action(chord);
        if chord.has_command_modifier() {
            match action {
                Some(BrowserAction::Suspend) => return AppAction::Suspend,
                Some(BrowserAction::Filter) => {
                    self.browser.begin_filter();
                    return AppAction::None;
                }
                _ => {}
            }
        }

        self.handle_browser_key(key, action)
    }

    pub(super) fn handle_mouse(&mut self, mouse: MouseEvent) {
        match mouse.kind {
            MouseEventKind::ScrollUp => self.browser.move_up(),
            MouseEventKind::ScrollDown => self.browser.move_down(),
            _ => {}
        }
    }

    pub(super) fn handle_paste(&mut self, text: &str) {
        if self.browser.filter_state() == FilterState::Editing {
            for character in text.chars().filter(|character| !character.is_control()) {
                self.browser.push_filter_char(character);
            }
        }
    }

    pub(super) fn after_editor(&mut self, result: Result<()>) {
        if let Err(error) = result {
            self.browser
                .add_error(format!("Failed to open editor: {error:#}"));
            self.browser.open_error();
        } else {
            self.browser.refresh();
        }
    }

    pub(super) fn after_pager(&mut self, result: Result<()>) {
        if let Err(error) = result {
            self.browser
                .add_error(format!("Failed to open pager: {error:#}"));
            self.browser.open_error();
        }
    }

    fn handle_browser_key(&mut self, key: KeyEvent, action: Option<BrowserAction>) -> AppAction {
        if self.browser.show_error() {
            self.browser.close_error();
            return AppAction::None;
        }
        if self.browser.filter_state() == FilterState::Editing {
            return self.handle_filter_key(key);
        }
        if key.code == KeyCode::Esc {
            if self.browser.show_full_help() {
                self.browser.toggle_help();
            } else {
                self.browser.cancel_filter();
            }
            return AppAction::None;
        }

        let Some(action) = action else {
            return AppAction::None;
        };
        match action {
            BrowserAction::Quit => return AppAction::Quit,
            BrowserAction::Suspend => return AppAction::Suspend,
            BrowserAction::Open => return self.open_selected_document(),
            BrowserAction::Edit => {
                if let Some(document) = self.browser.selected_document() {
                    return AppAction::OpenEditor(document.path.clone());
                }
            }
            BrowserAction::Refresh => self.browser.refresh(),
            BrowserAction::ToggleIgnored => self.browser.toggle_ignored_files(),
            BrowserAction::Filter => self.browser.begin_filter(),
            BrowserAction::Up => self.browser.move_up(),
            BrowserAction::Down => self.browser.move_down(),
            BrowserAction::First => self.browser.go_top(),
            BrowserAction::Last => self.browser.go_bottom(),
            BrowserAction::PageBack => self.browser.page_back(),
            BrowserAction::PageForward => self.browser.page_forward(),
            BrowserAction::NextSection => self.browser.next_section(),
            BrowserAction::ShowErrors => self.browser.open_error(),
            BrowserAction::ToggleHelp => self.browser.toggle_help(),
        }
        AppAction::None
    }

    fn handle_filter_key(&mut self, key: KeyEvent) -> AppAction {
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && matches!(key.code, KeyCode::Char('j' | 'k'))
        {
            return self.confirm_filter();
        }
        match key.code {
            KeyCode::Esc => self.browser.cancel_filter(),
            KeyCode::Enter | KeyCode::Tab | KeyCode::BackTab | KeyCode::Up | KeyCode::Down => {
                return self.confirm_filter();
            }
            KeyCode::Backspace => self.browser.pop_filter_char(),
            KeyCode::Char(character)
                if !key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT) =>
            {
                self.browser.push_filter_char(character);
            }
            _ => {}
        }
        AppAction::None
    }

    fn confirm_filter(&mut self) -> AppAction {
        self.browser.confirm_filter();
        AppAction::None
    }

    fn open_selected_document(&self) -> AppAction {
        self.browser
            .selected_document()
            .map(|document| AppAction::OpenPager(document.path.clone()))
            .unwrap_or(AppAction::None)
    }
}

#[cfg(test)]
mod tests {
    use super::super::discovery::DocumentEntry;
    use super::*;

    fn app(browser: BrowserState) -> App {
        App {
            keymap: Keymap::default(),
            styles: BrowserStyles::new(Default::default(), crate::terminal::OutputStyle::Disabled),
            browser,
            width: 80,
            height: 24,
        }
    }

    #[test]
    fn enter_returns_the_selected_document_for_the_existing_pager() {
        let browser = BrowserState::for_test(vec![DocumentEntry::for_test("README.md")], 24);
        let mut app = app(browser);

        let action = app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));

        assert!(matches!(action, AppAction::OpenPager(path) if path.as_os_str() == "README.md"));
    }

    #[test]
    fn control_f_starts_filtering() {
        let browser = BrowserState::for_test(vec![DocumentEntry::for_test("README.md")], 24);
        let mut app = app(browser);

        app.handle_key(KeyEvent::new(KeyCode::Char('f'), KeyModifiers::CONTROL));

        assert_eq!(app.browser.filter_state(), FilterState::Editing);
    }

    #[test]
    fn escape_closes_full_help_without_clearing_browser_state() {
        let browser = BrowserState::for_test(
            vec![
                DocumentEntry::for_test("README.md"),
                DocumentEntry::for_test("README-RU.md"),
                DocumentEntry::for_test("DOC.md"),
            ],
            24,
        );
        let mut app = app(browser);
        app.browser.begin_filter();
        app.browser.set_filter("readme");
        app.browser.confirm_filter();
        assert_eq!(app.browser.filter_state(), FilterState::Applied);
        app.browser.toggle_help();
        assert!(app.browser.show_full_help());

        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

        assert!(!app.browser.show_full_help());
        assert_eq!(app.browser.filter_state(), FilterState::Applied);
        assert_eq!(app.browser.query(), "readme");
    }

    #[test]
    fn period_toggles_git_ignored_files() {
        let browser = BrowserState::for_test(Vec::new(), 24);
        let mut app = app(browser);

        app.handle_key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::NONE));
        assert!(app.browser.show_ignored_files());

        app.handle_key(KeyEvent::new(KeyCode::Char('.'), KeyModifiers::NONE));
        assert!(!app.browser.show_ignored_files());
    }

    #[test]
    fn undeclared_modifiers_do_not_trigger_plain_shortcuts() {
        for modifiers in [KeyModifiers::CONTROL, KeyModifiers::ALT] {
            let mut app = app(BrowserState::for_test(
                vec![DocumentEntry::for_test("README.md")],
                24,
            ));
            for character in ['q', 'e'] {
                let action = app.handle_key(KeyEvent::new(KeyCode::Char(character), modifiers));
                assert!(
                    matches!(action, AppAction::None),
                    "{modifiers:?} {character}"
                );
            }
        }
    }

    #[test]
    fn control_shortcuts_work_while_editing_the_filter() {
        let mut app = app(BrowserState::for_test(
            vec![
                DocumentEntry::for_test("docs/one.md"),
                DocumentEntry::for_test("docs/two.md"),
            ],
            24,
        ));
        let control = |character| KeyEvent::new(KeyCode::Char(character), KeyModifiers::CONTROL);
        app.browser.begin_filter();
        for character in ['d', 'o'] {
            app.handle_key(KeyEvent::new(KeyCode::Char(character), KeyModifiers::NONE));
        }
        assert_eq!(app.browser.query(), "do");

        app.handle_key(control('j'));
        assert_eq!(app.browser.filter_state(), FilterState::Applied);
        assert_eq!(app.browser.selected_path(), Some("docs/one.md"));
        app.handle_key(control('j'));
        assert_eq!(app.browser.selected_path(), Some("docs/two.md"));

        app.handle_key(control('f'));
        assert_eq!(app.browser.filter_state(), FilterState::Editing);
        assert!(matches!(app.handle_key(control('z')), AppAction::Suspend));
        assert!(matches!(app.handle_key(control('c')), AppAction::Quit));
    }
}
