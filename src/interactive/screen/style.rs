use super::*;

pub(super) fn styled(
    text: &str,
    foreground: Option<Color>,
    background: Option<Color>,
    bold: bool,
    output_style: OutputStyle,
) -> String {
    let mut style = AnsiStyle::new();
    if let Some(foreground) = foreground {
        style = style.fg(foreground);
    }
    if let Some(background) = background {
        style = style.bg(background);
    }
    if bold {
        style = style.bold();
    }
    style.apply(text, output_style)
}

pub(super) fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::Rgb { r, g, b }
}

pub(super) fn sanitize_display(text: &str) -> String {
    text.chars()
        .map(|character| {
            if character.is_control() {
                ' '
            } else {
                character
            }
        })
        .collect()
}

pub(super) fn truncate_plain(text: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    if display_width(text) <= width {
        return text.to_string();
    }
    let content_width = width.saturating_sub(display_width(ELLIPSIS));
    let mut output = String::new();
    let mut used = 0;
    for character in text.chars() {
        let character_width = character.width().unwrap_or(0);
        if used + character_width > content_width {
            break;
        }
        output.push(character);
        used += character_width;
    }
    output.push_str(ELLIPSIS);
    output
}

pub(super) fn truncate_styled(text: &str, width: usize) -> String {
    if display_width_ansi(text) <= width {
        return text.to_string();
    }
    let content_width = width.saturating_sub(display_width(ELLIPSIS));
    let mut output = String::new();
    let mut used = 0;
    let mut truncated = width == 0;
    let mut characters = text.chars().peekable();
    while let Some(character) = characters.next() {
        if character == '\x1b' {
            output.push_str(&consume_escape_sequence(&mut characters));
        } else if !truncated {
            used += character.width().unwrap_or(0);
            truncated = used > content_width;
            if truncated {
                output.push_str(ELLIPSIS);
            } else {
                output.push(character);
            }
        }
    }
    output
}
