use crossterm::{
    SynchronizedUpdate,
    cursor::MoveTo,
    queue,
    terminal::{Clear, ClearType},
};

use std::{cmp::Ordering, fmt::Display, io::Write};

use super::term;
use crate::{PagerState, error::MinusError};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum AppendStyle {
    PartialUpdate((usize, usize)),

    FullRedraw,
}

pub(in crate::minus_core) fn draw_for_change(
    out: &mut impl Write,
    ps: &mut PagerState,
    new_upper_mark: &mut usize,
) -> Result<(), MinusError> {
    let line_count = ps.screen.formatted_lines_count();

    // Scroll bounds must use the panel-aware viewport height.
    let writable_rows = ps.content_rows();

    let lower_bound = ps.upper_mark.saturating_add(writable_rows).min(line_count);
    *new_upper_mark = (*new_upper_mark).min(ps.max_upper_mark());
    let new_lower_bound = new_upper_mark.saturating_add(writable_rows).min(line_count);

    let redraw = ps.prompt_panel_rows() > 0;
    #[cfg(feature = "search")]
    let redraw = redraw || ps.search_is_active() || ps.toc_visible();
    if redraw {
        if *new_upper_mark == ps.upper_mark {
            return Ok(());
        }
        ps.upper_mark = *new_upper_mark;
        draw_full(out, ps)?;
        return Ok(());
    }

    let delta = new_upper_mark.abs_diff(ps.upper_mark);
    // Large jumps redraw at most one viewport; downward bounds still use the clamped lower bound.
    let normalized_delta = delta.min(writable_rows);

    if *new_upper_mark == ps.upper_mark {
        return Ok(());
    }

    out.sync_update(|out| -> Result<(), MinusError> {
        let (start, end) = match (*new_upper_mark).cmp(&ps.upper_mark) {
            Ordering::Greater => {
                queue!(
                    out,
                    crossterm::terminal::ScrollUp(normalized_delta.try_into().unwrap())
                )?;
                term::move_cursor(
                    out,
                    0,
                    writable_rows
                        .saturating_sub(normalized_delta)
                        .try_into()
                        .unwrap(),
                    false,
                )?;
                queue!(out, Clear(ClearType::CurrentLine))?;

                if delta < writable_rows {
                    (lower_bound, new_lower_bound)
                } else {
                    (*new_upper_mark, new_lower_bound)
                }
            }
            Ordering::Less => {
                queue!(
                    out,
                    crossterm::terminal::ScrollDown(normalized_delta.try_into().unwrap())
                )?;
                term::move_cursor(out, 0, 0, false)?;

                (
                    *new_upper_mark,
                    new_upper_mark.saturating_add(normalized_delta),
                )
            }
            Ordering::Equal => return Ok(()),
        };

        let lines = ps.render_rows_for_display(start, end);
        write_raw_lines(out, &lines, Some("\r"))?;

        ps.upper_mark = *new_upper_mark;
        ps.format_prompt()?;

        if ps.show_prompt {
            super::display::write_prompt_view(out, ps)?;
        }
        out.flush()?;

        Ok(())
    })??;

    Ok(())
}

pub(crate) fn write_prompt_view(out: &mut impl Write, ps: &PagerState) -> Result<(), MinusError> {
    let prompt_row: u16 = ps
        .prompt_row()
        .try_into()
        .map_err(|_| MinusError::Conversion)?;
    start_prompt_row(out, prompt_row, ps.output_styling)?;
    write!(out, "{}", ps.displayed_prompt)?;
    write_prompt_panel(out, ps.visible_prompt_panel())?;
    out.flush()?;
    Ok(())
}

pub(crate) fn start_prompt_row(
    out: &mut impl Write,
    prompt_row: u16,
    output_styling: bool,
) -> Result<(), MinusError> {
    write!(out, "{}\r", MoveTo(0, prompt_row))?;
    if output_styling {
        write!(out, "{}", crossterm::style::Attribute::Reset)?;
    }
    Ok(())
}

pub(crate) fn write_prompt_panel(out: &mut impl Write, panel: &[String]) -> Result<(), MinusError> {
    for line in panel {
        write!(out, "\r\n\r{line}")?;
    }
    Ok(())
}

pub(in crate::minus_core) fn draw_full(
    out: &mut impl Write,
    ps: &mut PagerState,
) -> Result<(), MinusError> {
    let mut frame = Vec::new();
    encode_full(&mut frame, ps)?;
    out.sync_update(|out| out.write_all(&frame))??;
    Ok(())
}

#[cfg(feature = "search")]
pub(crate) fn draw_toc_update(out: &mut impl Write, ps: &mut PagerState) -> Result<(), MinusError> {
    ps.format_prompt()?;
    let mut frame = Vec::new();
    ps.draw_toc(&mut frame)?;
    if ps.show_prompt {
        write_prompt_view(&mut frame, ps)?;
    }
    out.sync_update(|out| out.write_all(&frame))??;
    Ok(())
}

fn encode_full(out: &mut impl Write, ps: &mut PagerState) -> Result<(), MinusError> {
    ps.format_prompt()?;
    term::move_cursor(out, 0, 0, false)?;
    term::clear_entire_screen(out, false)?;

    write_from_pagerstate(out, ps)?;

    #[cfg(feature = "search")]
    ps.draw_toc(out)?;

    if ps.show_prompt {
        write_prompt_view(out, ps)?;
    }

    out.flush().map_err(MinusError::Draw)
}

pub(in crate::minus_core) fn draw_selection_rows(
    out: &mut impl Write,
    ps: &PagerState,
    start: usize,
    end: usize,
) -> Result<(), MinusError> {
    let viewport_start = ps.upper_mark;
    let viewport_end = viewport_start.saturating_add(ps.content_rows());
    let first_row = start.max(viewport_start);
    let last_row = end.min(viewport_end.saturating_sub(1));
    if first_row > last_row || viewport_start >= viewport_end {
        return Ok(());
    }

    let rows = ps.render_rows_for_display(first_row, last_row.saturating_add(1));
    out.sync_update(|out| -> Result<(), MinusError> {
        for (offset, row) in rows.iter().enumerate() {
            let screen_row = first_row
                .saturating_sub(viewport_start)
                .saturating_add(offset)
                .try_into()
                .map_err(|_| MinusError::Conversion)?;
            queue!(out, MoveTo(0, screen_row), Clear(ClearType::CurrentLine))?;
            write!(out, "\r{row}")?;
        }
        #[cfg(feature = "search")]
        ps.draw_toc(out)?;
        Ok(())
    })??;
    Ok(())
}

pub(in crate::minus_core) fn draw_append_text<L: Display + AsRef<str>>(
    out: &mut impl Write,
    rows: usize,
    prev_unterminated: usize,
    prev_fmt_lines_count: usize,
    fmt_text: &[L],
) -> Result<(), MinusError> {
    if prev_fmt_lines_count < rows {
        term::move_cursor(
            out,
            0,
            prev_fmt_lines_count
                .saturating_sub(prev_unterminated)
                .try_into()
                .unwrap(),
            false,
        )?;
        let available_rows = rows.saturating_sub(
            prev_fmt_lines_count
                .saturating_sub(prev_unterminated)
                .saturating_add(1),
        );
        let num_appendable = fmt_text.len().min(available_rows);
        if num_appendable >= 1 {
            crossterm::execute!(out, crossterm::terminal::Clear(ClearType::CurrentLine))?;
        }
        for line in &fmt_text[0..num_appendable] {
            write!(out, "{line}\r\n\r")?;
        }
        out.flush()?;
    }
    Ok(())
}

fn write_from_pagerstate(out: &mut impl Write, ps: &mut PagerState) -> Result<(), MinusError> {
    let line_count = ps.screen.formatted_lines_count();

    let writable_rows = ps.content_rows();
    ps.upper_mark = ps.upper_mark.min(ps.max_upper_mark());
    let lower_mark = ps.upper_mark.saturating_add(writable_rows).min(line_count);

    let display_lines = ps.render_rows_for_display(ps.upper_mark, lower_mark);
    write_raw_lines(out, &display_lines, Some("\r"))
}

#[cfg(feature = "search")]
pub(crate) fn write_search_rows<L: Display + AsRef<str>>(
    out: &mut impl Write,
    lines: &[L],
    cols: usize,
    line_wrapping: bool,
    left_mark: usize,
    prefix_width: usize,
) -> crate::Result {
    term::move_cursor(out, 0, 0, false)?;
    term::clear_entire_screen(out, false)?;
    if line_wrapping {
        write_raw_lines(out, lines, Some("\r"))
    } else {
        write_lines_in_horizontal_scroll(out, lines, cols, left_mark, prefix_width)
    }
}

#[cfg(any(feature = "search", test))]
fn write_lines_in_horizontal_scroll<L: AsRef<str>>(
    out: &mut impl Write,
    lines: &[L],
    cols: usize,
    start: usize,
    prefix_width: usize,
) -> crate::Result {
    for line in lines {
        let (view, _) =
            crate::screen::horizontal_scroll_view(line.as_ref(), cols, start, prefix_width);
        writeln!(out, "\r{view}")?;
    }
    Ok(())
}

pub(in crate::minus_core) fn write_raw_lines<L: Display>(
    out: &mut impl Write,
    lines: &[L],
    initial: Option<&str>,
) -> Result<(), MinusError> {
    for line in lines {
        writeln!(out, "{}{line}", initial.unwrap_or(""))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
