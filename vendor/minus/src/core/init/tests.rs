use super::dispatch_input_event;
#[cfg(feature = "search")]
use crate::{LineNavigation, SearchMode};
use crate::{
    PagerState,
    input::{DefaultInputClassifier, HashedEventRegister, InputEvent},
    minus_core::commands::Command,
};
use crossbeam_channel::unbounded;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
#[cfg(feature = "search")]
use parking_lot::Condvar;
use parking_lot::Mutex;
use std::sync::Arc;

fn dispatch_keys(pager: PagerState, keys: &[(char, KeyEventKind)]) -> Vec<InputEvent> {
    let (tx, rx) = unbounded();
    let state = Arc::new(Mutex::new(pager));
    #[cfg(feature = "search")]
    let input_active = Arc::new((Mutex::new(true), Condvar::new()));

    for &(c, kind) in keys {
        let key = KeyEvent::new_with_kind(KeyCode::Char(c), KeyModifiers::NONE, kind);
        dispatch_input_event(
            Event::Key(key),
            &tx,
            &state,
            #[cfg(feature = "search")]
            &input_active,
        )
        .unwrap();
    }

    rx.try_iter()
        .filter_map(|command| match command {
            Command::UserInput(input) => Some(input),
            _ => None,
        })
        .collect()
}

#[test]
fn numeric_prefix_is_consumed_once_before_the_queue_is_drained() {
    use KeyEventKind::{Press, Release, Repeat};

    let keys = [
        ('1', Press),
        ('1', Release),
        ('0', Press),
        ('0', Release),
        ('j', Press),
        ('j', Release),
        ('j', Press),
        ('5', Press),
        ('5', Repeat),
        ('5', Release),
        ('j', Press),
    ];
    let mut legacy = PagerState::new().unwrap();
    legacy.input_classifier = Box::new(DefaultInputClassifier);

    for pager in [PagerState::new().unwrap(), legacy] {
        assert_eq!(
            dispatch_keys(pager, &keys),
            [
                InputEvent::UpdateUpperMark(10),
                InputEvent::UpdateUpperMark(1),
                InputEvent::UpdateUpperMark(55),
            ]
        );
    }
}

#[test]
fn custom_actions_bound_to_digit_releases_still_run() {
    let mut pager = PagerState::new().unwrap();
    let mut bindings = HashedEventRegister::default();
    bindings.insert_wild_event_matcher(|_, _| InputEvent::SelectAll);
    pager.input_classifier = Box::new(bindings);

    let inputs = dispatch_keys(pager, &[('2', KeyEventKind::Release)]);
    assert_eq!(inputs, [InputEvent::SelectAll]);
}

#[cfg(feature = "search")]
#[test]
fn input_prompts_pause_the_general_event_reader_before_queueing() {
    let (tx, rx) = unbounded();
    let state = Arc::new(Mutex::new(PagerState::new().unwrap()));
    let input_active = Arc::new((Mutex::new(true), Condvar::new()));

    let connected = dispatch_input_event(
        Event::Key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE)),
        &tx,
        &state,
        &input_active,
    )
    .unwrap();

    assert!(connected);
    assert!(!*input_active.0.lock());
    assert!(matches!(
        rx.try_recv(),
        Ok(Command::UserInput(InputEvent::Search(SearchMode::Forward)))
    ));

    state.lock().line_navigation =
        Some(LineNavigation::new("1 text", vec![Some(1)], vec![Some(1)]));
    *input_active.0.lock() = true;
    let connected = dispatch_input_event(
        Event::Key(KeyEvent::new(KeyCode::Char(':'), KeyModifiers::NONE)),
        &tx,
        &state,
        &input_active,
    )
    .unwrap();

    assert!(connected);
    assert!(!*input_active.0.lock());
    assert!(matches!(
        rx.try_recv(),
        Ok(Command::UserInput(InputEvent::GoToLine))
    ));
}
