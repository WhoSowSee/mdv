#![allow(clippy::trivial_regex)]

use super::{IncrementalSearchOpts, SearchMode, incremental_preview};
use crate::PagerState;

#[test]
fn logical_lines_start_after_all_wrapped_rows() {
    let mut state = PagerState::new().unwrap();
    state.cols = 4;
    state.append_str("abcd ef\nnext").unwrap();
    let options = IncrementalSearchOpts::from(&state);

    assert_eq!(options.first_row_for_line(0), Some(0));
    assert_eq!(options.first_row_for_line(1), Some(2));
    assert_eq!(options.first_row_for_line(2), None);
}

#[test]
fn preview_limit_counts_wrapped_rows() {
    let mut state = PagerState::new().unwrap();
    state.cols = 8;
    state.search_state.last_search_query = "target".into();
    state.append_str(&"\n".repeat(19_998)).unwrap();
    state.append_str("last target\n").unwrap();

    let preview = |state: &PagerState| {
        super::open_search_input(&mut Vec::new(), state, SearchMode::Forward)
            .unwrap()
            .preview_upper_mark
    };
    assert_eq!(preview(&state), Some(20_000 - state.content_rows()));
    state.append_str("more\n").unwrap();
    assert_eq!(preview(&state), None);
}

#[test]
fn extending_a_literal_reuses_excluded_rows_until_backspace() {
    use super::{Event, KeyCode, KeyEvent, KeyModifiers, SearchOpts, handle_key_press};

    let mut state = PagerState::new().unwrap();
    state.append_str("top\ncat\nend\n").unwrap();
    let mut opts = SearchOpts::for_mode(&state, SearchMode::Forward);
    for (key, skipped) in [
        (KeyCode::Char('c'), 0),
        (KeyCode::Char('a'), 0),
        (KeyCode::Char('r'), 1),
        (KeyCode::Char('s'), 3),
        (KeyCode::Backspace, 0),
    ] {
        opts.ev = Some(Event::Key(KeyEvent::new(key, KeyModifiers::NONE)));
        handle_key_press(&mut Vec::new(), &mut opts, |search| {
            let options = search.incremental_search_options.as_ref().unwrap();
            assert_eq!(options.skipped_rows, skipped, "{key:?}");
            (state.search_state.incremental_search_condition)(search)
        })
        .unwrap();
    }
}

#[test]
fn preview_skips_rows_in_the_requested_direction() {
    let mut state = PagerState::new().unwrap();
    state.rows = 2;
    state.append_str("hit\nhit\nhit\n").unwrap();
    state.upper_mark = 1;
    let mut options = IncrementalSearchOpts::from(&state);
    options.skipped_rows = 1;
    let query = super::compile_query("hit").unwrap();

    for (mode, top) in [(SearchMode::Forward, 2), (SearchMode::Reverse, 0)] {
        let preview = incremental_preview(&options, &query, mode).unwrap();
        assert_eq!(preview.upper_mark, top);
    }
}

#[test]
fn long_unicode_queries_preserve_text_positions_beyond_terminal_coordinates() {
    use super::*;
    let mut state = PagerState::new().unwrap();
    state.search_state.search_mode = SearchMode::Forward;
    state.search_state.last_search_query = "😀".repeat(65535);
    let mut options = SearchOpts::from(&state);
    assert_eq!(options.cursor_position, 65536);
    assert_eq!(options.word_index.last(), Some(&65535));
    assert_eq!(
        byte_index_at_character_position(&options.string, 65536),
        options.string.len()
    );
    options.ev = Some(Event::Key(KeyEvent::new(KeyCode::End, KeyModifiers::NONE)));
    let mut out = Vec::new();
    handle_key_press(&mut out, &mut options, |_| false).unwrap();
    assert_eq!(options.cursor_position, 65536);
    let cursor = cursor::MoveTo(options.cols - 1, options.rows);
    assert!(
        String::from_utf8(out)
            .unwrap()
            .ends_with(&cursor.to_string())
    );
}

#[test]
fn unstyled_preview_and_selected_query_keep_search_behavior() {
    let mut state = PagerState::new().unwrap();
    state.output_styling = false;
    state.screen.orig_text = "before\nmatch here\nafter\n".to_string();
    state.search_state.last_search_query = "match".to_string();
    state.search_state.search_mode = super::SearchMode::Forward;
    state.reformat_display().unwrap();
    let options = IncrementalSearchOpts::from(&state);
    let query = regex::Regex::new("match").unwrap();
    let preview = incremental_preview(&options, &query, SearchMode::Forward).unwrap();
    assert!(preview.rows.iter().any(|row| row.contains("match")));
    assert!(preview.rows.iter().all(|row| !row.contains('\x1b')));
    let mut output = Vec::new();
    let search = super::open_search_input(&mut output, &state, SearchMode::Forward).unwrap();
    assert!(search.query_selected);
    let output = String::from_utf8(output).unwrap();
    assert!(output.contains("/match"));
    assert!(!output.contains(super::INVERT.as_str()));
}

#[test]
fn preview_highlights_matches_before_confirmation() {
    const FOREGROUND: &str = "\x1b[38;2;130;170;255m";
    const CURRENT_BACKGROUND: &str = "\x1b[48;2;80;103;151m";
    const OTHER_BACKGROUND: &str = "\x1b[48;2;43;53;75m";

    let mut state = PagerState::new().unwrap();
    state.cols = 80;
    state.rows = 5;
    state.screen.orig_text = format!(
        "before\n{FOREGROUND}match here match\x1b[0m\n{FOREGROUND}match again\x1b[0m\nafter\n"
    );
    state.reformat_display().unwrap();
    let options = IncrementalSearchOpts::from(&state);
    let query = regex::Regex::new("match").unwrap();

    let preview = incremental_preview(&options, &query, SearchMode::Forward).unwrap();
    let matching_rows = preview
        .rows
        .iter()
        .filter(|row| row.contains("match"))
        .collect::<Vec<_>>();

    assert_eq!(matching_rows.len(), 2);
    assert!(matching_rows.iter().all(|row| row.contains(FOREGROUND)));
    assert_eq!(
        matching_rows
            .iter()
            .map(|row| row.matches(CURRENT_BACKGROUND).count())
            .sum::<usize>(),
        1
    );
    assert_eq!(
        matching_rows
            .iter()
            .map(|row| row.matches(OTHER_BACKGROUND).count())
            .sum::<usize>(),
        2
    );

    state.highlight_styles.search = crate::HighlightColors {
        foreground: Some(crate::PromptColor::Black),
        background: Some(crate::PromptColor::Green),
    };
    state.highlight_styles.search_current = crate::HighlightColors {
        foreground: Some(crate::PromptColor::Reset),
        background: Some(crate::PromptColor::Red),
    };
    let options = IncrementalSearchOpts::from(&state);
    let preview = incremental_preview(&options, &query, SearchMode::Forward).unwrap();
    let custom = preview
        .rows
        .iter()
        .map(std::borrow::Cow::as_ref)
        .collect::<String>();
    assert!(
        custom.contains("\x1b[39;101m") && custom.contains("\x1b[30;102m"),
        "{custom:?}"
    );
    state.highlight_styles = crate::HighlightStyles::default();
    state.color_depth = crate::ColorDepth::Ansi16;
    state.search_state.search_mode = super::SearchMode::Forward;
    let mut search = super::SearchOpts::from(&state);
    search.compiled_regex = Some(query);
    for enabled in [true, false] {
        let mut output = Vec::new();
        super::run_incremental_search(&mut output, &mut search, |_| enabled).unwrap();
        let output = String::from_utf8(output).unwrap();
        assert!(!output.contains("38;") && !output.contains("48;"));
        if enabled {
            assert!(output.contains("\x1b[30;103m"));
        }
    }
}

#[test]
fn preview_reports_backfilled_viewport_position() {
    let mut state = PagerState::new().unwrap();
    state.cols = 80;
    state.rows = 4;
    state.screen.orig_text = "zero\none\ntwo\nthree\nfour\nfive\ntarget\n".to_string();
    state.reformat_display().unwrap();
    let options = IncrementalSearchOpts::from(&state);
    let query = regex::Regex::new("target").unwrap();

    let preview = incremental_preview(&options, &query, SearchMode::Forward).unwrap();

    assert_eq!(
        preview.upper_mark,
        state
            .screen
            .formatted_lines_count()
            .saturating_sub(state.content_rows())
    );
    assert!(preview.rows.last().unwrap().contains("target"));
}

#[test]
fn preview_selects_the_directional_occurrence_across_wrapped_rows() {
    use SearchMode::{Forward, Reverse};
    let mut state = PagerState::new().unwrap();
    state.cols = 7;
    state.rows = 3;
    state.append_str("top\nhit space Hit HIT\nend\n").unwrap();
    assert_eq!(state.screen.formatted_lines_count(), 5);
    state.highlight_styles.search_current.background = Some(crate::PromptColor::Red);
    let query = super::compile_query("hit").unwrap();
    for (mode, origin, top, offset, active) in [
        (Reverse, 0, 3, 0, "HIT"),
        (Reverse, 2, 1, 0, "hit"),
        (Reverse, 3, 3, 0, "HIT"),
        (Forward, 2, 2, 1, "Hit"),
        (Forward, 3, 3, 0, "Hit"),
    ] {
        state.upper_mark = origin;
        let options = IncrementalSearchOpts::from(&state);
        let preview = incremental_preview(&options, &query, mode).unwrap();
        assert_eq!(preview.upper_mark, top);
        assert!(
            preview.rows[offset].contains(&format!("\x1b[101m{active}")),
            "{:?}",
            preview.rows
        );
    }
}

#[test]
fn reverse_search_skips_the_line_number_gutter_and_keeps_unicode_ranges() {
    let mut state = PagerState::new().unwrap();
    state.line_numbers = crate::LineNumbers::Enabled;
    state
        .append_str("текст\nёлка \x1b[32mЁЛКА\x1b[0m\n")
        .unwrap();
    let options = IncrementalSearchOpts::from(&state);
    let mode = SearchMode::Reverse;
    let number = super::compile_query("1").unwrap();
    assert!(incremental_preview(&options, &number, mode).is_none());
    let query = super::compile_query("ёлка").unwrap();
    let preview = incremental_preview(&options, &query, mode).unwrap();
    assert!(preview.rows[1].contains("ЁЛКА"));

    let mut matches = Vec::new();
    super::index_matches(
        &state.screen.formatted_lines,
        &query,
        state.line_number_padding(),
        &mut matches,
    );
    let selected = matches[mode.initial_index(&matches, 0).unwrap()];
    assert_eq!(selected.row, 1);
    assert_eq!(selected.range, super::SearchRange { start: 5, end: 9 });
}
