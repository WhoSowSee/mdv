use super::*;
use crate::keymap::{KeyAction, KeyChord};
use minus::input::crossterm_event::{
    Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind,
};

pub(super) struct PagerInputClassifier {
    pub(super) keymap: Keymap<PagerAction>,
    pub(super) default: HashedEventRegister<RandomState>,
    pub(super) editor_requested: Arc<AtomicBool>,
    pub(super) editor_enabled: bool,
    pub(super) help_panel: HelpPanel,
    pub(super) help_theme: crate::theme::PagerTheme,
    pub(super) pager: Pager,
    pub(super) document: Arc<RwLock<PagerDocument>>,
    pub(super) refresh: Option<RefreshCallback>,
    pub(super) reload_in_progress: Arc<AtomicBool>,
}

impl PagerInputClassifier {
    fn set_help_visible(&self, visible: bool, width: usize, toc: bool) {
        let result = if visible {
            let lines = if toc {
                super::help::build_toc_help_panel(width, &self.keymap, &self.help_theme)
            } else {
                self.help_panel.render(width, &self.help_theme)
            };
            lines
                .map_err(minus::error::MinusError::from)
                .and_then(|lines| self.pager.set_prompt_panel(lines))
        } else {
            self.pager.clear_prompt_panel()
        };
        if let Err(error) = result {
            let _ = self.pager.send_message(single_line_message(&format!(
                "Failed to update help: {error}"
            )));
        }
    }

    fn copy_contents(&self, selected_text: Option<String>) {
        let Some(text) = selected_text.filter(|text| !text.is_empty()) else {
            return;
        };
        let pager = self.pager.clone();
        thread::spawn(move || {
            report_operation_result(
                &pager,
                copy_document_contents(text),
                "Copied contents",
                "Failed to copy contents",
            );
        });
    }

    fn reload_document(&self) {
        let Some(refresh) = self.refresh.clone() else {
            return;
        };
        if self
            .reload_in_progress
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return;
        }

        let pager = self.pager.clone();
        let document = self.document.clone();
        let reload_in_progress = self.reload_in_progress.clone();
        thread::spawn(move || {
            let result = refresh()
                .and_then(|refreshed| apply_refreshed_document(&pager, &document, refreshed));
            reload_in_progress.store(false, Ordering::SeqCst);
            report_operation_result(&pager, result, "Reloaded document", "Failed to reload file");
        });
    }

    fn cycle_line_numbers(&self) -> bool {
        match cycle_line_number_mode(&self.pager, &self.document) {
            Ok(changed) => changed,
            Err(error) => {
                let _ = self.pager.send_message(single_line_message(&format!(
                    "Failed to change line-number mode: {error}"
                )));
                true
            }
        }
    }
}

impl InputClassifier for PagerInputClassifier {
    fn classify_input(&self, event: Event, state: &PagerState) -> Option<InputEvent> {
        let help_visible = state.prompt_panel_rows() > 0;
        if help_visible && let Event::Resize(width, _) = &event {
            self.set_help_visible(true, usize::from(*width), state.toc_visible());
        }
        let action = pager_action(&self.keymap, &event);
        let native_event = native_event(action, &event);
        let default_action = match &native_event {
            Some(event) => self.default.classify_input(event.clone(), state),
            None => Some(InputEvent::Ignore),
        };
        let opens_input_prompt = matches!(
            default_action,
            Some(InputEvent::Search(_) | InputEvent::GoToLine)
        );
        match help_input_action(action, &event, help_visible, opens_input_prompt) {
            HelpInputAction::Toggle => {
                self.set_help_visible(!help_visible, state.cols, state.toc_visible());
                return None;
            }
            HelpInputAction::Dismiss => {
                self.set_help_visible(false, state.cols, state.toc_visible());
                return None;
            }
            HelpInputAction::DismissAndForward => {
                self.set_help_visible(false, state.cols, state.toc_visible())
            }
            HelpInputAction::Forward => {}
        }

        if let Some(toc_action) = native_event
            .as_ref()
            .and_then(|event| state.toc_input(event))
        {
            if help_visible {
                self.set_help_visible(false, state.cols, state.toc_visible());
            }
            return Some(toc_action);
        }

        match action {
            Some(PagerAction::LineNumbers) if self.cycle_line_numbers() => None,
            Some(PagerAction::Copy) => {
                self.copy_contents(state.selected_text());
                None
            }
            Some(PagerAction::Reload) if self.refresh.is_some() => {
                self.reload_document();
                None
            }
            Some(PagerAction::Edit) if self.editor_enabled => {
                self.editor_requested.store(true, Ordering::SeqCst);
                Some(InputEvent::Exit)
            }
            _ if is_right_click(&event) => {
                self.copy_contents(state.selected_text());
                None
            }
            _ => default_action,
        }
    }
}

pub(super) fn pager_action(keymap: &Keymap<PagerAction>, event: &Event) -> Option<PagerAction> {
    let Event::Key(key) = event else {
        return None;
    };
    let action = keymap.action(KeyChord::from(*key))?;
    match key.kind {
        KeyEventKind::Press => Some(action),
        KeyEventKind::Repeat => action.controls_toc().then_some(action),
        KeyEventKind::Release => None,
    }
}

pub(super) fn native_event(action: Option<PagerAction>, event: &Event) -> Option<Event> {
    match (action, event) {
        // `l` keeps scrolling right in documents without line-number views.
        (Some(PagerAction::LineNumbers), Event::Key(key))
            if KeyChord::from(*key) == KeyChord::char('l') =>
        {
            PagerAction::ScrollRight.native_key().map(Event::Key)
        }
        (Some(action), _) => action.native_key().map(Event::Key),
        (None, Event::Key(key)) => {
            PagerAction::is_reserved(KeyChord::from(*key)).then(|| event.clone())
        }
        (None, _) => Some(event.clone()),
    }
}

#[derive(Debug, Eq, PartialEq)]
pub(super) enum HelpInputAction {
    Toggle,
    Dismiss,
    DismissAndForward,
    Forward,
}

pub(super) fn help_input_action(
    action: Option<PagerAction>,
    event: &Event,
    help_visible: bool,
    opens_input_prompt: bool,
) -> HelpInputAction {
    if action == Some(PagerAction::ToggleHelp) {
        HelpInputAction::Toggle
    } else if help_visible && is_escape_key(event) {
        HelpInputAction::Dismiss
    } else if help_visible && opens_input_prompt {
        HelpInputAction::DismissAndForward
    } else {
        HelpInputAction::Forward
    }
}

fn is_escape_key(event: &Event) -> bool {
    matches!(
        event,
        Event::Key(key)
            if key.kind == KeyEventKind::Press
                && key.modifiers == KeyModifiers::NONE
                && key.code == KeyCode::Esc
    )
}

pub(super) fn is_right_click(event: &Event) -> bool {
    matches!(
        event,
        Event::Mouse(mouse)
            if mouse.kind == MouseEventKind::Down(MouseButton::Right)
                && mouse.modifiers == KeyModifiers::NONE
    )
}
