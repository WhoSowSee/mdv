use super::*;
use crate::theme::{BrowserTheme, Color};

pub(in crate::interactive) struct BrowserStyles {
    pub(super) output: OutputStyle,
    pub(super) accent: AnsiStyle,
    pub(super) file_name: AnsiStyle,
    pub(super) date: AnsiStyle,
    pub(super) selected_date: AnsiStyle,
    pub(super) filter_input: AnsiStyle,
    pub(super) logo: AnsiStyle,
    pub(super) help_key: AnsiStyle,
    pub(super) help_label: AnsiStyle,
    pub(super) separator: AnsiStyle,
    pub(super) error: AnsiStyle,
}

impl BrowserStyles {
    pub(in crate::interactive) fn new(theme: BrowserTheme, output: OutputStyle) -> Self {
        let foreground = |color: Option<Color>| AnsiStyle {
            fg_color: color.map(Into::into),
            ..AnsiStyle::default()
        };
        let accent = foreground(theme.accent);
        Self {
            output,
            logo: AnsiStyle {
                bg_color: accent.fg_color,
                ..foreground(theme.logo).bold()
            },
            accent,
            file_name: foreground(theme.file_name),
            date: foreground(theme.date),
            selected_date: foreground(theme.selected_date),
            filter_input: foreground(theme.filter_input),
            help_key: foreground(theme.help_key),
            help_label: foreground(theme.help_label),
            separator: foreground(theme.separator),
            error: AnsiStyle {
                bg_color: theme.error_background.map(Into::into),
                ..foreground(theme.error_text)
            },
        }
    }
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
