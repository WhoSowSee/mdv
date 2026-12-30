use super::{
    Clear, ClearType, Duration, Event, FetchInputResult, INVERT, InputStatus, KeyCode, KeyEvent,
    KeyEventKind, KeyModifiers, MinusError, NORMAL, PagerState, SearchMode, SearchOpts, Write,
    byte_index_at_character_position, compile_query, cursor, event, query_end_position,
    run_incremental_search, term, word_start_positions,
};
use crate::screen::horizontal_scroll_view;
use crate::selection::strip_ansi;
use std::borrow::Cow;
use unicode_width::UnicodeWidthStr;

#[allow(clippy::too_many_lines)]
pub(super) fn handle_key_press<O, F>(
    out: &mut O,
    so: &mut SearchOpts<'_>,
    incremental_search_condition: F,
) -> crate::Result
where
    O: Write,
    F: Fn(&SearchOpts<'_>) -> bool,
{
    const FIRST_AVAILABLE_COLUMN: usize = 1;
    let Some(event) = so.ev.as_ref() else {
        return Ok(());
    };
    let last_available_column = query_end_position(&so.string);

    let refresh_display = |out: &mut O, so: &mut SearchOpts<'_>| -> Result<(), MinusError> {
        // A longer literal cannot match a skipped row, but a regex edit can.
        let extends_literal = so.compiled_regex.as_ref().is_some_and(|previous| {
            so.string.starts_with(previous.as_str())
                && so.string.bytes().all(|b| b.is_ascii_alphanumeric())
        });
        if !extends_literal && let Some(iso) = &mut so.incremental_search_options {
            iso.skipped_rows = 0;
        }
        so.compiled_regex = if so.string.is_empty() {
            None
        } else {
            compile_query(&so.string)
        };

        so.preview_upper_mark = run_incremental_search(out, so, incremental_search_condition)?;
        Ok(())
    };
    let update = match event {
        Event::Key(KeyEvent { kind, .. }) if *kind != KeyEventKind::Press => return Ok(()),
        Event::Key(KeyEvent {
            code: KeyCode::Esc,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            so.input_status = InputStatus::Cancelled;
            return Ok(());
        }
        Event::Key(KeyEvent {
            code: KeyCode::Backspace,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            if !clear_selected_query(so) {
                if so.cursor_position == FIRST_AVAILABLE_COLUMN {
                    return Ok(());
                }
                so.cursor_position = so.cursor_position.saturating_sub(1);
                let byte_index = byte_index_at_character_position(&so.string, so.cursor_position);
                so.string.remove(byte_index);
            }
            so.word_index = word_start_positions(&so.string);
            refresh_display(out, so)?;
            InputUpdate::Edit
        }
        Event::Key(KeyEvent {
            code: KeyCode::Delete,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            if !clear_selected_query(so) {
                if so.cursor_position >= last_available_column {
                    return Ok(());
                }
                let byte_index = byte_index_at_character_position(&so.string, so.cursor_position);
                so.string.remove(byte_index);
            }
            so.word_index = word_start_positions(&so.string);
            refresh_display(out, so)?;
            InputUpdate::Edit
        }
        Event::Key(KeyEvent {
            code: KeyCode::Enter,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            so.input_status = InputStatus::Confirmed;
            return Ok(());
        }
        Event::Key(KeyEvent {
            code: KeyCode::Left,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            if collapse_query_selection(out, so, FIRST_AVAILABLE_COLUMN)? {
                return Ok(());
            }
            if so.cursor_position == FIRST_AVAILABLE_COLUMN {
                return Ok(());
            }
            so.cursor_position = so.cursor_position.saturating_sub(1);
            InputUpdate::Cursor
        }
        Event::Key(KeyEvent {
            code: KeyCode::Left,
            modifiers: KeyModifiers::CONTROL,
            ..
        }) => {
            if collapse_query_selection(out, so, FIRST_AVAILABLE_COLUMN)? {
                return Ok(());
            }
            so.cursor_position = *so
                .word_index
                .iter()
                .rfind(|c| c < &&so.cursor_position)
                .unwrap_or(&FIRST_AVAILABLE_COLUMN);
            InputUpdate::Cursor
        }
        Event::Key(KeyEvent {
            code: KeyCode::Right,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            if collapse_query_selection(out, so, last_available_column)? {
                return Ok(());
            }
            if so.cursor_position >= last_available_column {
                return Ok(());
            }
            so.cursor_position = so.cursor_position.saturating_add(1);
            InputUpdate::Cursor
        }
        Event::Key(KeyEvent {
            code: KeyCode::Right,
            modifiers: KeyModifiers::CONTROL,
            ..
        }) => {
            if collapse_query_selection(out, so, last_available_column)? {
                return Ok(());
            }
            so.cursor_position = *so
                .word_index
                .iter()
                .find(|c| c > &&so.cursor_position)
                .unwrap_or(&last_available_column);
            InputUpdate::Cursor
        }
        Event::Key(KeyEvent {
            code: KeyCode::Home,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            if collapse_query_selection(out, so, FIRST_AVAILABLE_COLUMN)? {
                return Ok(());
            }
            so.cursor_position = 1;
            InputUpdate::Cursor
        }
        Event::Key(KeyEvent {
            code: KeyCode::End,
            modifiers: KeyModifiers::NONE,
            ..
        }) => {
            if collapse_query_selection(out, so, last_available_column)? {
                return Ok(());
            }
            so.cursor_position = last_available_column;
            InputUpdate::Cursor
        }
        Event::Key(KeyEvent {
            code: KeyCode::Char(c),
            modifiers,
            ..
        }) if modifiers.is_empty() || *modifiers == KeyModifiers::SHIFT => {
            let c = *c;
            clear_selected_query(so);
            let byte_index = byte_index_at_character_position(&so.string, so.cursor_position);
            so.string.insert(byte_index, c);
            so.word_index = word_start_positions(&so.string);
            refresh_display(out, so)?;
            so.cursor_position = so.cursor_position.saturating_add(1);
            InputUpdate::Edit
        }
        _ => return Ok(()),
    };
    write_search_input(out, so, update)
}

#[derive(Clone, Copy)]
enum InputUpdate {
    Open,
    Edit,
    Cursor,
}

fn write_search_input(
    out: &mut impl Write,
    so: &SearchOpts<'_>,
    update: InputUpdate,
) -> crate::Result {
    let cols = usize::from(so.cols);
    let cursor = byte_index_at_character_position(&so.string, so.cursor_position);
    let (before, after) = so.string.split_at(cursor);
    let mut cursor_width = before.width();
    let mut prompt_width = strip_ansi(&so.prompt).width();
    let scroll = so
        .incremental_search_options
        .as_ref()
        .is_some_and(|iso| !iso.prompt_panel.is_empty())
        && prompt_width + cursor_width + after.width() >= cols;

    if scroll || !matches!(update, InputUpdate::Cursor) {
        let mut prompt = Cow::Borrowed(so.prompt.as_str());
        let query = if scroll {
            // Reserve two cells for a wide character and one for the cursor.
            let limit = cols.saturating_sub(3);
            if prompt_width > limit {
                prompt = horizontal_scroll_view(&so.prompt, limit, 0, 0).0;
                prompt_width = strip_ansi(&prompt).width();
            }
            let available = cols.saturating_sub(prompt_width);
            let left = cursor_width.saturating_sub(available.saturating_sub(1));
            let (visible, skipped) = horizontal_scroll_view(&so.string, available, left, 0);
            if skipped > 0 {
                let position = so.cursor_position.saturating_sub(skipped);
                cursor_width =
                    visible[..byte_index_at_character_position(&visible, position)].width();
            }
            visible
        } else {
            Cow::Borrowed(so.string.as_str())
        };

        term::move_cursor(out, 0, so.rows, false)?;
        write!(out, "\r{}{prompt}", Clear(ClearType::CurrentLine))?;
        if so.query_selected && so.output_styling {
            write!(out, "{}{query}{}", *INVERT, *NORMAL)?;
        } else {
            write!(out, "{query}")?;
        }
        if matches!(update, InputUpdate::Open) {
            write!(out, "{}", cursor::Show)?;
        }
    }

    let column = (prompt_width + cursor_width).min(cols.saturating_sub(1));
    term::move_cursor(
        out,
        column.try_into().map_err(|_| MinusError::Conversion)?,
        so.rows,
        true,
    )
}

pub(super) fn clear_selected_query(search_opts: &mut SearchOpts<'_>) -> bool {
    if !search_opts.query_selected {
        return false;
    }
    search_opts.string.clear();
    search_opts.cursor_position = 1;
    search_opts.query_selected = false;
    true
}

pub(super) fn collapse_query_selection(
    out: &mut impl std::io::Write,
    search_opts: &mut SearchOpts<'_>,
    cursor_position: usize,
) -> Result<bool, MinusError> {
    if !search_opts.query_selected {
        return Ok(false);
    }
    search_opts.query_selected = false;
    search_opts.cursor_position = cursor_position;
    write_search_input(out, search_opts, InputUpdate::Edit)?;
    Ok(true)
}

pub(super) fn open_search_input<'a>(
    out: &mut impl std::io::Write,
    ps: &'a PagerState,
    mode: SearchMode,
) -> Result<SearchOpts<'a>, MinusError> {
    let mut search_opts = SearchOpts::for_mode(ps, mode);
    if search_opts.compiled_regex.is_some() {
        search_opts.preview_upper_mark = run_incremental_search(
            out,
            &mut search_opts,
            &ps.search_state.incremental_search_condition,
        )?;
    }

    write_search_input(out, &search_opts, InputUpdate::Open)?;
    Ok(search_opts)
}

pub(crate) fn fetch_input(
    out: &mut impl std::io::Write,
    ps: &PagerState,
    mode: SearchMode,
) -> Result<FetchInputResult, MinusError> {
    let mut search_opts = open_search_input(out, ps, mode)?;
    loop {
        if event::poll(Duration::from_millis(100)).map_err(|e| MinusError::HandleEvent(e.into()))? {
            let ev = event::read().map_err(|e| MinusError::HandleEvent(e.into()))?;
            search_opts.ev = Some(ev);
            handle_key_press(
                out,
                &mut search_opts,
                &ps.search_state.incremental_search_condition,
            )?;
            search_opts.ev = None;
        }
        if search_opts.input_status.done() {
            break;
        }
    }
    term::move_cursor(out, 0, search_opts.rows, false)?;
    write!(out, "{}{}", Clear(ClearType::CurrentLine), cursor::Hide)?;
    out.flush()?;

    Ok(search_opts.into())
}
