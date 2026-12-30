use crate::{PagerState, error::MinusError, minus_core::utils::term};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{Clear, ClearType},
};
use std::{io::Write, num::IntErrorKind, time::Duration};

#[derive(Clone, Copy)]
pub(crate) enum LineInputResult {
    Cancelled,
    Confirmed(Option<usize>),
}

fn parse_line_number(input: &str) -> Option<usize> {
    match input.parse::<usize>() {
        Ok(0) => None,
        Ok(line) => Some(line),
        Err(error) if *error.kind() == IntErrorKind::PosOverflow => input
            .bytes()
            .all(|b| b.is_ascii_digit())
            .then_some(usize::MAX),
        Err(_) => None,
    }
}

pub(crate) fn fetch_line_number(
    out: &mut impl Write,
    pager: &PagerState,
) -> Result<LineInputResult, MinusError> {
    let mut input = String::new();
    draw_input(out, pager, &input)?;

    let result = loop {
        if !event::poll(Duration::from_millis(100))
            .map_err(|error| MinusError::HandleEvent(error.into()))?
        {
            continue;
        }
        let event = event::read().map_err(|error| MinusError::HandleEvent(error.into()))?;
        let Event::Key(key) = event else {
            continue;
        };
        if key.kind != KeyEventKind::Press || key.modifiers != KeyModifiers::NONE {
            continue;
        }
        match key.code {
            KeyCode::Esc => break LineInputResult::Cancelled,
            KeyCode::Enter => break LineInputResult::Confirmed(parse_line_number(&input)),
            KeyCode::Backspace => {
                input.pop();
                draw_input(out, pager, &input)?;
            }
            KeyCode::Char(character) if character.is_ascii_digit() => {
                input.push(character);
                draw_input(out, pager, &input)?;
            }
            _ => {}
        }
    };

    let row = prompt_row(pager)?;
    term::move_cursor(out, 0, row, false)?;
    write!(out, "{}{}", Clear(ClearType::CurrentLine), cursor::Hide)?;
    out.flush()?;
    Ok(result)
}

fn draw_input(out: &mut impl Write, pager: &PagerState, input: &str) -> Result<(), MinusError> {
    let row = prompt_row(pager)?;
    let column = input
        .chars()
        .count()
        .saturating_add(1)
        .try_into()
        .unwrap_or(u16::MAX);
    term::move_cursor(out, 0, row, false)?;
    write!(
        out,
        "{}:{input}{}",
        Clear(ClearType::CurrentLine),
        cursor::Show
    )?;
    term::move_cursor(out, column, row, false)?;
    out.flush().map_err(MinusError::Draw)
}

fn prompt_row(pager: &PagerState) -> Result<u16, MinusError> {
    pager
        .prompt_row()
        .try_into()
        .map_err(|_| MinusError::Conversion)
}

#[cfg(test)]
mod tests {
    use super::parse_line_number;

    #[test]
    fn only_positive_overflow_saturates() {
        assert_eq!(parse_line_number("00042"), Some(42));
        let overflow = format!("{}0", usize::MAX);
        assert_eq!(parse_line_number(&overflow), Some(usize::MAX));
        assert_eq!(parse_line_number(&format!("{overflow}x")), None);
        for input in ["", "0", "000", "-1", "12x"] {
            assert_eq!(parse_line_number(input), None, "{input:?}");
        }
    }
}
