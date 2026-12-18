use super::*;

#[test]
fn input_sequential_text() {
    let mut search_opts = new_search_opts(SearchMode::Forward);
    let mut out = Vec::with_capacity(1500);
    for (i, c) in "text search matches".chars().enumerate() {
        search_opts.ev = Some(make_event_from_keycode(KeyCode::Char(c)));
        handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
        assert_eq!(search_opts.input_status, InputStatus::Active);
        assert_eq!(search_opts.cursor_position, i + 2);
    }
    search_opts.ev = Some(make_event_from_keycode(KeyCode::Enter));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
    assert_eq!(search_opts.word_index, vec![1, 5, 6, 12, 13]);
    assert_eq!(&search_opts.string, "text search matches");
    assert_eq!(search_opts.input_status, InputStatus::Confirmed);
}

#[test]
fn preview_updates_case_when_editing_a_query() {
    let mut state = crate::PagerState::new().unwrap();
    state.rows = 6;
    state.cols = 40;
    state.screen.orig_text = "ERROR".to_string();
    state.search_state.search_mode = SearchMode::Forward;
    state.reformat_display().unwrap();
    let mut opts = SearchOpts::from(&state);
    for (key, found) in [
        (KeyCode::Char('e'), true),
        (KeyCode::Char('R'), false),
        (KeyCode::Backspace, true),
    ] {
        opts.ev = Some(make_event_from_keycode(key));
        handle_key_press(&mut Vec::new(), &mut opts, |_| true).unwrap();
        assert_eq!(opts.preview_upper_mark.is_some(), found, "{key:?}");
    }
}

#[test]
fn shortening_the_query_restores_the_original_view() {
    let mut state = crate::PagerState::new().unwrap();
    state.rows = 5;
    state.prompt_panel = vec![crate::PromptLine::plain("shortcuts").unwrap()];
    state
        .append_str("intro\nheading\nbody\ncat\ncar\nmore\nend\n")
        .unwrap();
    state.upper_mark = 1;
    let mut opts = SearchOpts::for_mode(&state, SearchMode::Forward);

    for (key, top) in [
        (KeyCode::Char('c'), None),
        (KeyCode::Char('a'), Some(1)),
        (KeyCode::Char('r'), Some(4)),
        (KeyCode::Backspace, Some(1)),
    ] {
        opts.ev = Some(make_event_from_keycode(key));
        handle_key_press(
            &mut Vec::new(),
            &mut opts,
            &state.search_state.incremental_search_condition,
        )
        .unwrap();
        assert_eq!(opts.preview_upper_mark, top, "{key:?}");
    }
}

#[test]
fn preview_rechecks_overlapping_matches_and_recovers_after_a_miss() {
    let mut state = crate::PagerState::new().unwrap();
    state.rows = 3;
    state.append_str("top\naaab\nbegin\naa\nend\n").unwrap();
    state.upper_mark = 2;

    for (mode, first) in [(SearchMode::Forward, 2), (SearchMode::Reverse, 1)] {
        let mut opts = SearchOpts::for_mode(&state, mode);
        for (c, top) in [
            ('a', Some(first)),
            ('a', Some(first)),
            ('b', Some(1)),
            ('x', None),
            ('?', Some(1)),
        ] {
            opts.ev = Some(make_event_from_keycode(KeyCode::Char(c)));
            handle_key_press(&mut Vec::new(), &mut opts, |_| true).unwrap();
            assert_eq!(opts.preview_upper_mark, top, "{mode:?} {}", opts.string);
        }
    }
}

#[test]
fn shifted_unicode_query_supports_navigation_and_deletion() {
    let mut search_opts = new_search_opts(SearchMode::Forward);
    let mut out = Vec::new();
    search_opts.ev = Some(Event::Key(KeyEvent {
        code: KeyCode::Char('Å'),
        kind: KeyEventKind::Press,
        modifiers: KeyModifiers::SHIFT,
        state: KeyEventState::NONE,
    }));

    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

    for c in "ngström".chars() {
        search_opts.ev = Some(make_event_from_keycode(KeyCode::Char(c)));
        handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
    }

    assert_eq!(search_opts.string, "Ångström");
    assert_eq!(search_opts.cursor_position, 9);

    search_opts.ev = Some(make_event_from_keycode(KeyCode::Left));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
    search_opts.ev = Some(make_event_from_keycode(KeyCode::Backspace));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

    assert_eq!(search_opts.string, "Ångstrm");
    assert_eq!(search_opts.cursor_position, 7);

    search_opts.ev = Some(make_event_from_keycode(KeyCode::Home));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
    search_opts.ev = Some(make_event_from_keycode(KeyCode::Delete));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

    assert_eq!(search_opts.string, "ngstrm");
    assert_eq!(search_opts.cursor_position, 1);
}

#[test]
fn editing_without_a_preview_keeps_the_panel_below_the_search_prompt() {
    let mut state = crate::PagerState::new().unwrap();
    state.search_prompts = Some(("Find ↓: ".to_string(), "Find ↑: ".to_string()));
    state.prompt_panel = vec![
        crate::PromptLine::plain("help one").unwrap(),
        crate::PromptLine::plain("help two").unwrap(),
    ];
    state.format_prompt().unwrap();
    let mut search_opts = SearchOpts::for_mode(&state, SearchMode::Reverse);
    search_opts.ev = Some(make_event_from_keycode(KeyCode::Char('x')));
    let mut out = Vec::new();

    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

    let rendered = String::from_utf8(out).unwrap();
    assert!(rendered.contains("Find ↑: x"));
    assert!(rendered.ends_with(&MoveTo(9, search_opts.rows).to_string()));
    assert_eq!(usize::from(search_opts.rows), state.prompt_row());
    assert!(rendered.contains(&state.displayed_prompt_panel.join("\r\n\r")));
    assert_eq!(rendered.matches("help ").count(), 2);
}

#[test]
fn editing_and_clearing_a_match_redraws_the_panel_below_the_input_row() {
    let mut state = crate::PagerState::new().unwrap();
    state.rows = 7;
    state.prompt_panel = vec![crate::PromptLine::plain("keys").unwrap()];
    state.append_str("first\nrust\n").unwrap();
    let mut out = Vec::new();
    let mut opts = open_search_input(&mut out, &state, SearchMode::Forward).unwrap();
    assert!(String::from_utf8_lossy(&out).contains(&crossterm::cursor::Show.to_string()));

    for (key, preview) in [(KeyCode::Char('r'), true), (KeyCode::Backspace, false)] {
        out.clear();
        opts.ev = Some(make_event_from_keycode(key));
        handle_key_press(&mut out, &mut opts, |_| true).unwrap();
        assert_eq!(opts.preview_upper_mark.is_some(), preview);
        let rendered = String::from_utf8_lossy(&out);
        let (before_panel, _) = rendered.split_once("keys").expect("missing panel");
        assert!(before_panel.contains(&MoveTo(0, 5).to_string()));
    }
}

#[test]
fn restored_preview_respects_panel_visibility() {
    let mut state = crate::PagerState::new().unwrap();
    state.output_styling = false;
    state.prompt_panel = vec![crate::PromptLine::plain("shortcuts").unwrap()];
    state.append_str("first\nmatch\nlast\n").unwrap();
    state.search_state.last_search_query = "match".into();

    for visible in [true, false] {
        state.show_prompt = visible;
        let mut out = Vec::new();
        let opts = open_search_input(&mut out, &state, SearchMode::Forward).unwrap();
        let rendered = String::from_utf8(out).unwrap();
        assert!(opts.preview_upper_mark.is_some());
        assert!(rendered.contains("/match"));
        assert_eq!(rendered.contains("shortcuts"), visible);
        assert!(!rendered.contains(&Attribute::Reset.to_string()));
    }
}

#[test]
fn search_reserves_the_input_row_when_the_panel_fills_the_terminal() {
    let mut state = crate::PagerState::new().unwrap();
    state.rows = 2;
    state.prompt_panel = vec![
        crate::PromptLine::plain("visible").unwrap(),
        crate::PromptLine::plain("clipped").unwrap(),
    ];
    state.format_prompt().unwrap();
    let mut opts = SearchOpts::for_mode(&state, SearchMode::Forward);
    opts.ev = Some(make_event_from_keycode(KeyCode::Char('[')));
    let mut out = Vec::new();

    handle_key_press(&mut out, &mut opts, |_| true).unwrap();

    let rendered = String::from_utf8(out).unwrap();
    assert!(rendered.contains("visible"));
    assert!(!rendered.contains("clipped"));
    assert!(rendered.ends_with(&MoveTo(2, 0).to_string()));
}

#[test]
fn narrow_prompt_leaves_room_for_the_query_and_cursor() {
    let mut state = crate::PagerState::new().unwrap();
    state.search_prompts = Some(("Find ↓: ".into(), "Find ↑: ".into()));
    state.prompt_panel = vec![crate::PromptLine::plain("keys").unwrap()];
    state.search_state.last_search_query = "ab界".into();

    for cols in [8, 9] {
        state.cols = cols;
        state.format_prompt().unwrap();
        let mut out = Vec::new();
        let opts = open_search_input(&mut out, &state, SearchMode::Reverse).unwrap();
        let rendered = String::from_utf8(out).unwrap();
        assert!(rendered.contains('界'), "{cols} columns");
        assert!(rendered.ends_with(&MoveTo(opts.cols - 1, opts.rows).to_string()));
        assert_eq!(opts.string, "ab界");
    }
}

#[test]
fn long_queries_scroll_with_the_cursor_above_the_panel() {
    let mut state = crate::PagerState::new().unwrap();
    state.cols = 6;
    state.output_styling = false;
    state.prompt_panel = vec![crate::PromptLine::plain("keys").unwrap()];
    state.format_prompt().unwrap();
    state.search_state.last_search_query = "ab界cde".into();
    let mut out = Vec::new();
    let mut opts = open_search_input(&mut out, &state, SearchMode::Forward).unwrap();
    let rendered = String::from_utf8(out).unwrap();
    assert!(rendered.contains("/cde"));
    assert!(rendered.ends_with(&MoveTo(4, opts.rows).to_string()));

    let mut out = Vec::new();
    opts.ev = Some(make_event_from_keycode(KeyCode::Home));
    handle_key_press(&mut out, &mut opts, |_| true).unwrap();
    let rendered = String::from_utf8(out).unwrap();
    assert!(rendered.contains("/ab界c"));
    assert!(!rendered.contains("/ab界cd"));

    let mut out = Vec::new();
    opts.ev = Some(make_event_from_keycode(KeyCode::End));
    handle_key_press(&mut out, &mut opts, |_| true).unwrap();
    assert!(String::from_utf8(out).unwrap().contains("/cde"));
    assert_eq!(opts.string, "ab界cde");
}

#[test]
fn restored_query_is_selected_and_previewed_in_the_requested_direction() {
    let pager = crate::Pager::new();
    pager.set_search_prompt("Find: ").unwrap();
    let mut state = crate::PagerState::generate_initial_state(&pager.rx).unwrap();
    state.rows = 3;
    state
        .append_str("top\npager first\nmiddle\nPAGER last\nend\n")
        .unwrap();
    state.search_state.search_mode = SearchMode::Forward;
    state.search_state.last_search_query = "pager".to_string();
    let mut out = Vec::new();

    let mut search_opts = open_search_input(&mut out, &state, SearchMode::Reverse).unwrap();

    assert_eq!(search_opts.preview_upper_mark, Some(3));
    assert!(String::from_utf8_lossy(&out).contains("PAGER"));
    assert_eq!(search_opts.string, "pager");
    assert_eq!(search_opts.cursor_position, 6);
    assert!(search_opts.query_selected);

    search_opts.ev = Some(make_event_from_keycode(KeyCode::Left));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

    assert_eq!(search_opts.string, "pager");
    assert_eq!(search_opts.cursor_position, 1);
    assert!(!search_opts.query_selected);
    let rendered = String::from_utf8(out).unwrap();
    assert!(rendered.contains(&format!(
        "Find: {}pager{}",
        Attribute::Reverse,
        Attribute::NoReverse
    )));
    assert!(rendered.contains(&MoveTo(11, search_opts.rows).to_string()));
}

#[test]
fn deleting_selected_query_returns_an_empty_cancelled_draft() {
    for key_code in [KeyCode::Backspace, KeyCode::Delete] {
        let mut state = crate::PagerState::new().unwrap();
        state.search_state.search_mode = SearchMode::Forward;
        state.search_state.last_search_query = "pager".to_string();
        let mut search_opts = SearchOpts::from(&state);
        let mut out = Vec::new();

        search_opts.ev = Some(make_event_from_keycode(key_code));
        handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

        assert_eq!(search_opts.string, "");
        assert_eq!(search_opts.cursor_position, 1);
        assert!(search_opts.compiled_regex.is_none());
        assert_eq!(search_opts.input_status, InputStatus::Active);

        search_opts.ev = Some(make_event_from_keycode(KeyCode::Esc));
        handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

        assert_eq!(search_opts.string, "");
        assert_eq!(search_opts.input_status, InputStatus::Cancelled);
    }
}

#[test]
fn input_complex_sequential_text() {
    let mut search_opts = new_search_opts(SearchMode::Forward);
    let mut out = Vec::with_capacity(1500);
    for (i, c) in "this is@complex-text_search?query".chars().enumerate() {
        search_opts.ev = Some(make_event_from_keycode(KeyCode::Char(c)));
        handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
        assert_eq!(search_opts.input_status, InputStatus::Active);
        assert_eq!(search_opts.cursor_position, i + 2);
    }
    search_opts.ev = Some(make_event_from_keycode(KeyCode::Enter));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();
    assert_eq!(search_opts.word_index, vec![1, 5, 6, 8, 9, 16, 17, 28, 29]);
    assert_eq!(&search_opts.string, "this is@complex-text_search?query");
    assert_eq!(search_opts.input_status, InputStatus::Confirmed);
}

#[test]
fn escape_cancels_a_non_empty_search_without_clearing_it() {
    let (mut search_opts, mut out, _, query) = pretest_setup_forward_search();

    search_opts.ev = Some(make_event_from_keycode(KeyCode::Esc));
    handle_key_press(&mut out, &mut search_opts, |_| false).unwrap();

    assert_eq!(search_opts.string, query);
    assert_eq!(search_opts.input_status, InputStatus::Cancelled);
}
