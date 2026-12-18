#![allow(clippy::trivial_regex)]

use super::*;
use crate::{LineNavigation, PromptContext, search::SearchMode, state::Selection};

fn pager_with_search(text: &str, query: &str) -> PagerState {
    let mut pager = PagerState::new().unwrap();
    pager.screen.orig_text = text.to_string();
    pager.search_mode = SearchMode::Forward;
    pager.search_state.search_mode = SearchMode::Forward;
    pager.search_state.search_term = Some(regex::Regex::new(query).unwrap());
    pager.reformat_display().unwrap();
    pager
}

fn move_to_next_match(pager: &mut PagerState, command_queue: &mut CommandQueue) {
    handle_event(
        Command::UserInput(InputEvent::MoveToNextMatch(1)),
        pager,
        command_queue,
        &Arc::new(AtomicBool::new(false)),
    )
    .unwrap();
}

fn assert_io_commands(
    command_queue: &mut CommandQueue,
    expected: impl IntoIterator<Item = IoCommand>,
) {
    for command in expected {
        assert_eq!(command_queue.pop_front(), Some(Command::Io(command)));
    }
    assert!(command_queue.is_empty());
}

#[test]
fn mouse_selection_updates_while_search_is_active() {
    let mut pager = pager_with_search("pager\nother", "pager");
    let mut command_queue = CommandQueue::new_zero();
    let is_exited = Arc::new(AtomicBool::new(false));

    handle_event(
        Command::UserInput(InputEvent::StartSelection { x: 0, y: 0 }),
        &mut pager,
        &mut command_queue,
        &is_exited,
    )
    .unwrap();
    handle_event(
        Command::UserInput(InputEvent::UpdateSelection { x: 4, y: 0 }),
        &mut pager,
        &mut command_queue,
        &is_exited,
    )
    .unwrap();

    assert_eq!(
        pager.selection_anchor,
        Some(Selection {
            absolute_row: 0,
            col: 0,
        })
    );
    assert_eq!(
        pager.selection,
        Some(Selection {
            absolute_row: 0,
            col: 4,
        })
    );
    assert_eq!(pager.selected_text().as_deref(), Some("pager"));
    assert!(!command_queue.is_empty());
}

#[test]
fn next_match_scrolls_only_after_visible_occurrences() {
    let mut pager = pager_with_search("match and match\nmatch\nmatch\nmatch\n", "match");
    pager.rows = 4;
    let mut command_queue = CommandQueue::new_zero();

    assert_eq!(pager.content_rows(), 3);
    assert_eq!(pager.search_state.search_matches.len(), 5);

    move_to_next_match(&mut pager, &mut command_queue);

    assert_eq!(pager.search_state.search_mark, 1);
    assert_io_commands(&mut command_queue, [IoCommand::RedrawDisplay]);

    move_to_next_match(&mut pager, &mut command_queue);

    assert_eq!(pager.search_state.search_mark, 2);
    assert_io_commands(&mut command_queue, [IoCommand::RedrawDisplay]);

    move_to_next_match(&mut pager, &mut command_queue);

    assert_eq!(pager.search_state.search_mark, 3);
    assert_io_commands(&mut command_queue, [IoCommand::RedrawDisplay]);

    move_to_next_match(&mut pager, &mut command_queue);

    assert_eq!(pager.search_state.search_mark, 4);
    assert_io_commands(&mut command_queue, [IoCommand::SetUpperMark(1)]);
}

#[test]
fn previous_match_wraps_by_occurrence_and_scrolls_only_if_needed() {
    let mut pager = pager_with_search("match match\nline\nline\nmatch", "match");
    pager.rows = 4;
    let mut command_queue = CommandQueue::new_zero();
    let is_exited = Arc::new(AtomicBool::new(false));

    for (start, count, expected, redraw) in [
        (0, 1, 2, IoCommand::SetUpperMark(1)),
        (0, 5, 1, IoCommand::RedrawDisplay),
        (1, 3, 1, IoCommand::RedrawDisplay),
        (1, 1, 0, IoCommand::RedrawDisplay),
    ] {
        pager.search_state.search_mark = start;
        handle_event(
            Command::UserInput(InputEvent::MoveToPrevMatch(count)),
            &mut pager,
            &mut command_queue,
            &is_exited,
        )
        .unwrap();

        assert_eq!(
            pager.search_state.search_mark, expected,
            "start={start}, count={count}"
        );
        assert_io_commands(&mut command_queue, [redraw]);
    }
}

#[test]
fn cancelling_or_rejecting_a_reverse_query_preserves_the_active_search() {
    use search::InputStatus::{Cancelled, Confirmed};

    for (draft, input_status) in [("other", Cancelled), ("[", Confirmed)] {
        let mut state = pager_with_search("hit hit hit", "hit");
        state.search_state.search_mark = 1;
        let mut queue = CommandQueue::new_zero();
        handle_event(
            Command::UserInput(InputEvent::Search(SearchMode::Reverse)),
            &mut state,
            &mut queue,
            &Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
        assert_io_commands(
            &mut queue,
            [IoCommand::FetchSearchQuery(SearchMode::Reverse)],
        );
        apply_search_result(
            &mut state,
            &Pager::new(),
            &mut queue,
            search::FetchInputResult {
                search_mode: SearchMode::Reverse,
                string: draft.to_owned(),
                compiled_regex: search::compile_query(draft),
                input_status,
                preview_upper_mark: None,
            },
        )
        .unwrap();
        assert_eq!(state.search_state.search_mode, SearchMode::Forward);
        assert_eq!(state.search_state.search_mark, 1);
        assert_eq!(
            state.search_state.search_term.as_ref().unwrap().as_str(),
            "hit"
        );
        assert_eq!(state.search_state.last_search_query, draft);
    }
}

#[test]
fn confirmed_search_uses_the_top_row_and_document_order() {
    use SearchMode::{Forward, Reverse};

    let mut state = PagerState::new().unwrap();
    state.rows = 3;
    state
        .append_str("top\nhit\ncontext\nHit and HIT\nend\n")
        .unwrap();
    for (mode, origin, index, top) in [
        (Reverse, 0, 2, 3),
        (Reverse, 2, 0, 1),
        (Reverse, 3, 2, 3),
        (Forward, 2, 1, 2),
        (Forward, 3, 1, 3),
        (Forward, 4, 0, 1),
    ] {
        state.upper_mark = origin;
        let mut queue = CommandQueue::new_zero();
        apply_search_result(
            &mut state,
            &Pager::new(),
            &mut queue,
            search::FetchInputResult {
                search_mode: mode,
                string: "hit".to_owned(),
                compiled_regex: search::compile_query("hit"),
                input_status: search::InputStatus::Confirmed,
                preview_upper_mark: None,
            },
        )
        .unwrap();
        assert_io_commands(&mut queue, [IoCommand::RedrawDisplay]);
        let context = PromptContext::new(&state);
        assert_eq!(context.search_mode(), mode);
        assert_eq!(context.search_position(), Some((index + 1, 3)));
        assert_eq!(state.upper_mark, top);
    }
}

#[test]
fn rewrapping_preserves_the_selected_occurrence() {
    let mut state = pager_with_search("hit hit hit", "hit");
    state.search_state.search_mode = SearchMode::Reverse;
    state.search_state.search_mark = 1;
    state.cols = 5;
    state.reformat_display().unwrap();

    assert_eq!(PromptContext::new(&state).search_position(), Some((2, 3)));
    assert_eq!(state.search_state.search_matches[1].row, 1);
}

#[test]
fn mapped_reflow_preserves_a_match_on_the_same_source_line() {
    let mut state = pager_with_search("hit hit hit", "hit");
    state.line_navigation = Some(LineNavigation::from_current(vec![Some(1)]));
    state.search_state.search_mark = 1;
    state
        .replace_mapped_text(
            "hit\nhit hit".into(),
            Some(LineNavigation::from_current(vec![Some(1), Some(1)])),
        )
        .unwrap();

    assert_eq!(PromptContext::new(&state).search_position(), Some((2, 3)));
}

#[test]
fn reload_selects_from_the_restored_source_row_even_with_the_same_match_count() {
    let mut state = pager_with_search("top\nhit hit hit\nend", "hit");
    state.rows = 3;
    state.upper_mark = 1;
    state.search_state.search_mode = SearchMode::Reverse;
    state.search_state.search_mark = 2;
    state.line_navigation = Some(LineNavigation::from_current(vec![
        Some(1),
        Some(2),
        Some(3),
    ]));
    state.layout_renderer = Some(Arc::new(|_| {
        Ok((
            "top\ncontinued\nhit\nmore\nhit\nhit".into(),
            Some(LineNavigation::from_current(vec![
                Some(1),
                None,
                Some(2),
                Some(3),
                Some(4),
                Some(5),
            ])),
        ))
    }));

    state.refresh_layout().unwrap();

    assert_eq!(state.upper_mark, 2);
    assert_eq!(PromptContext::new(&state).search_position(), Some((1, 3)));
}

#[test]
fn replacing_plain_text_reselects_from_the_clamped_viewport() {
    let mut state = pager_with_search("hit\none\ntwo\nthree\nhit", "hit");
    state.rows = 4;
    state.upper_mark = 3;
    handle_event(
        Command::SetData("hit\nmiddle\nhit".into()),
        &mut state,
        &mut CommandQueue::new_zero(),
        &Arc::new(AtomicBool::new(false)),
    )
    .unwrap();

    assert_eq!(state.upper_mark, 1);
    assert_eq!(PromptContext::new(&state).search_position(), Some((2, 2)));
}

#[test]
fn confirmed_reverse_search_excludes_line_numbers() {
    let mut state = PagerState::new().unwrap();
    state.line_numbers = crate::LineNumbers::Enabled;
    state.append_str("one\ntwo\n").unwrap();
    apply_search_result(
        &mut state,
        &Pager::new(),
        &mut CommandQueue::new_zero(),
        search::FetchInputResult {
            search_mode: SearchMode::Reverse,
            string: "1".into(),
            compiled_regex: search::compile_query("1"),
            input_status: search::InputStatus::Confirmed,
            preview_upper_mark: None,
        },
    )
    .unwrap();

    assert!(state.search_state.search_matches.is_empty());
}
