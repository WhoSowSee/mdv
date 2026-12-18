use super::*;

#[cfg(feature = "search")]
#[test]
fn cancel_search_clears_highlights_but_keeps_the_query_for_reuse() {
    let mut ps = pager_with_active_search();
    let mut command_queue = CommandQueue::new_zero();
    let is_exited = Arc::new(AtomicBool::new(false));
    assert!(!ps.search_state.search_matches.is_empty());

    handle_event(
        Command::UserInput(InputEvent::CancelSearch),
        &mut ps,
        &mut command_queue,
        &is_exited,
    )
    .unwrap();

    assert!(ps.search_state.search_term.is_none());
    assert!(ps.search_state.search_matches.is_empty());
    assert_eq!(ps.search_mode, crate::search::SearchMode::Unknown);
    assert_eq!(
        ps.search_state.search_mode,
        crate::search::SearchMode::Unknown
    );
    assert!(!is_exited.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(
        command_queue.pop_front(),
        Some(Command::Io(IoCommand::RedrawDisplay))
    );

    handle_event(
        Command::UserInput(InputEvent::Search(crate::search::SearchMode::Forward)),
        &mut ps,
        &mut command_queue,
        &is_exited,
    )
    .unwrap();
    let Some(Command::Io(IoCommand::FetchSearchQuery(mode))) = command_queue.pop_front() else {
        panic!("missing search prompt");
    };
    let search_opts = crate::search::SearchOpts::for_mode(&ps, mode);

    assert_eq!(search_opts.string, "pager");
}

#[cfg(feature = "search")]
#[test]
fn confirming_an_unedited_restored_query_uses_smart_case() {
    let mut ps = PagerState::new().unwrap();
    ps.append_str("Error error ERROR").unwrap();
    ps.search_state.last_search_query = "error".to_string();
    let mut opts = crate::search::SearchOpts::for_mode(&ps, crate::SearchMode::Reverse);
    opts.input_status = crate::search::InputStatus::Confirmed;
    let result = opts.into();

    super::apply_search_result(
        &mut ps,
        &Pager::new(),
        &mut CommandQueue::new_zero(),
        result,
    )
    .unwrap();

    assert_eq!(ps.search_state.search_matches.len(), 3);
    assert_eq!(ps.search_state.search_mark, 2);
}

#[cfg(feature = "search")]
#[test]
fn manually_cleared_search_input_forgets_the_saved_query() {
    let mut ps = pager_with_active_search();
    let pager = Pager::new();
    let mut command_queue = CommandQueue::new_zero();

    super::apply_search_result(
        &mut ps,
        &pager,
        &mut command_queue,
        crate::search::FetchInputResult {
            search_mode: crate::SearchMode::Forward,
            string: String::new(),
            compiled_regex: None,
            input_status: crate::search::InputStatus::Cancelled,
            preview_upper_mark: None,
        },
    )
    .unwrap();

    assert_eq!(ps.search_state.last_search_query, "");
    assert!(ps.search_state.search_term.is_none());
    assert!(ps.search_state.search_matches.is_empty());
    assert_eq!(ps.search_mode, crate::search::SearchMode::Unknown);
    assert_eq!(
        command_queue.pop_front(),
        Some(Command::Io(IoCommand::RedrawDisplay))
    );

    ps.search_state.search_mode = crate::search::SearchMode::Forward;
    assert_eq!(crate::search::SearchOpts::from(&ps).string, "");
}

#[cfg(feature = "search")]
#[test]
fn cancelled_search_input_preserves_the_new_draft() {
    let mut ps = pager_with_active_search();
    let pager = Pager::new();
    let mut command_queue = CommandQueue::new_zero();

    super::apply_search_result(
        &mut ps,
        &pager,
        &mut command_queue,
        crate::search::FetchInputResult {
            search_mode: crate::SearchMode::Reverse,
            string: "[draft".to_string(),
            compiled_regex: None,
            input_status: crate::search::InputStatus::Cancelled,
            preview_upper_mark: None,
        },
    )
    .unwrap();

    assert_eq!(
        ps.search_state
            .search_term
            .as_ref()
            .map(regex::Regex::as_str),
        Some("pager")
    );
    assert_eq!(crate::search::SearchOpts::from(&ps).string, "[draft");
}

#[cfg(feature = "search")]
#[test]
fn cancelled_search_input_keeps_incremental_preview_position() {
    let mut ps = pager_with_active_search();
    let pager = Pager::new();
    let mut command_queue = CommandQueue::new_zero();

    super::apply_search_result(
        &mut ps,
        &pager,
        &mut command_queue,
        crate::search::FetchInputResult {
            search_mode: crate::SearchMode::Reverse,
            string: "pager".to_string(),
            compiled_regex: None,
            input_status: crate::search::InputStatus::Cancelled,
            preview_upper_mark: Some(1),
        },
    )
    .unwrap();

    assert_eq!(ps.upper_mark, 1);
    assert_eq!(
        command_queue.pop_front(),
        Some(Command::Io(IoCommand::RedrawDisplay))
    );
}

#[cfg(feature = "search")]
#[test]
fn empty_search_notification_is_dismissed_by_next_search() {
    let mut ps = PagerState::new().unwrap();
    let pager = Pager::new();
    let mut command_queue = CommandQueue::new_zero();
    let is_exited = Arc::new(AtomicBool::new(false));
    ps.screen.orig_text = TEST_STR.to_string();
    ps.search_state.search_term = Some(regex::Regex::new(r"missing\s+section").unwrap());
    ps.reformat_display().unwrap();
    ps.upper_mark = 3;

    assert!(ps.search_state.search_matches.is_empty());
    super::set_search_position(&mut ps, &pager).unwrap();
    assert_eq!(ps.upper_mark, 3);
    assert_eq!(
        super::NOT_FOUND_MESSAGE_DURATION,
        std::time::Duration::from_secs(2)
    );
    let notification = pager.rx.try_recv().unwrap();
    assert_eq!(
        notification,
        Command::SetTimedMessage {
            text: "No matches found".to_string(),
            id: 1,
        }
    );

    handle_event(notification, &mut ps, &mut command_queue, &is_exited).unwrap();
    assert_eq!(ps.message.as_deref(), Some("No matches found"));
    assert_eq!(ps.message_id, Some(1));
    assert_eq!(
        command_queue.pop_front(),
        Some(Command::Io(IoCommand::RedrawPrompt))
    );

    handle_event(
        Command::UserInput(InputEvent::Search(crate::search::SearchMode::Forward)),
        &mut ps,
        &mut command_queue,
        &is_exited,
    )
    .unwrap();

    assert_eq!(ps.message, None);
    assert_eq!(ps.message_id, None);
    assert_eq!(
        command_queue.pop_front(),
        Some(Command::Io(IoCommand::FetchSearchQuery(
            crate::SearchMode::Forward
        )))
    );
}

#[cfg(feature = "search")]
#[test]
fn missing_source_line_uses_the_standard_timed_notification() {
    let mut ps = PagerState::new().unwrap();
    let pager = Pager::new();
    let mut command_queue = CommandQueue::new_zero();
    ps.append_str("first\nthird").unwrap();
    ps.line_navigation = Some(LineNavigation::new(
        "1 first\n3 third",
        vec![Some(1), Some(3)],
        vec![Some(1), Some(3)],
    ));
    assert!(ps.begin_line_navigation().unwrap());

    super::apply_line_navigation_result(
        &mut ps,
        &pager,
        &mut command_queue,
        crate::line_navigation::LineInputResult::Confirmed(Some(2)),
    )
    .unwrap();

    assert!(!ps.line_navigation_is_active());
    assert_eq!(ps.screen.orig_text, "first\nthird");
    assert_eq!(
        command_queue.pop_front(),
        Some(Command::Io(IoCommand::RedrawDisplay))
    );
    assert_eq!(
        pager.rx.try_recv().unwrap(),
        Command::SetTimedMessage {
            text: "Line not found".to_string(),
            id: 1,
        }
    );
}

#[cfg(feature = "search")]
#[test]
fn exact_and_oversized_jumps_select_the_first_row_of_the_highest_line() {
    let mut ps = PagerState::new().unwrap();
    ps.append_str("title\nfirst part\nsecond part\n\nfootnote\n")
        .unwrap();
    ps.line_navigation = Some(LineNavigation::from_current(vec![
        Some(1),
        Some(3),
        Some(3),
        None,
        Some(2),
    ]));
    let pager = Pager::new();
    let mut queue = CommandQueue::new_zero();

    for requested in [3, 4, usize::MAX] {
        ps.upper_mark = 0;
        assert!(ps.begin_line_navigation().unwrap());
        super::apply_line_navigation_result(
            &mut ps,
            &pager,
            &mut queue,
            crate::line_navigation::LineInputResult::Confirmed(Some(requested)),
        )
        .unwrap();

        assert_eq!(ps.line_navigation_position(), Some(3));
        assert_eq!(ps.upper_mark, 1);
        assert!(ps.source_line_is_highlighted(1));
        assert_eq!(
            queue.pop_front(),
            Some(Command::Io(IoCommand::RedrawDisplay))
        );
        assert!(pager.rx.is_empty());
    }
}
