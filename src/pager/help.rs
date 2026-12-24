use crate::keymap::{KeyLabelStyle, Keymap, PagerAction};
use minus::{PromptColor, PromptError, PromptLine, PromptStyle};
use std::cmp::Reverse;
use unicode_width::UnicodeWidthStr;

mod row;
use row::HelpRow;

const HELP_BACKGROUND: PromptColor = PromptColor::Rgb {
    r: 27,
    g: 27,
    b: 27,
};
const MIN_HELP_COLUMN_WIDTH: usize = 26;
const HELP_GAP: usize = 2;

fn help_style(theme: &crate::theme::PagerTheme) -> PromptStyle {
    let style = super::styling::foreground(PromptStyle::default(), theme.help.as_ref());
    if theme.transparent {
        style
    } else {
        style.background(HELP_BACKGROUND)
    }
}

pub(super) fn build_toc_help_panel(
    width: usize,
    keymap: &Keymap<PagerAction>,
    theme: &crate::theme::PagerTheme,
) -> Result<Vec<PromptLine>, PromptError> {
    let style = help_style(theme);
    let pair = |first, second| keymap.pair_label(first, second, " or ", KeyLabelStyle::Title);
    let close_help = match keymap.label(&[PagerAction::ToggleHelp]) {
        keys if keys.is_empty() => "Esc".to_owned(),
        keys => format!("{keys} / Esc"),
    };
    let groups = [
        [
            ("1–9".to_owned(), "select / cycle"),
            (
                pair(PagerAction::TocPreviousEntry, PagerAction::TocNextEntry),
                "entries",
            ),
            (
                pair(PagerAction::TocNextSection, PagerAction::TocPreviousSection),
                "sections",
            ),
            ("Mouse click".to_owned(), "select"),
        ],
        [
            (
                pair(PagerAction::TocScrollUp, PagerAction::TocScrollDown),
                "scroll",
            ),
            ("Mouse wheel".to_owned(), "scroll"),
            (keymap.label(&[PagerAction::ToggleToc]), "close contents"),
            (close_help, "close help"),
        ],
    ];
    let groups = groups.map(|group| {
        let items = group
            .into_iter()
            .filter(|(keys, _)| !keys.is_empty())
            .collect::<Vec<_>>();
        let key_width = items
            .iter()
            .map(|(keys, _)| keys.width())
            .max()
            .unwrap_or(0);
        items
            .into_iter()
            .map(|(keys, description)| {
                let padding = " ".repeat(key_width - keys.width() + HELP_GAP);
                format!("{keys}{padding}{description}")
            })
            .collect::<Vec<_>>()
    });
    let mut lines = vec![blank_line(style)];
    let required_width = groups
        .iter()
        .flatten()
        .map(|text| text.width())
        .max()
        .unwrap_or(0)
        * 2
        + 4;
    let rows = if width >= required_width {
        let column = width.saturating_sub(4) / 2;
        (0..groups[0].len().max(groups[1].len()))
            .map(|index| {
                let [left, right] =
                    [0, 1].map(|group| groups[group].get(index).map_or("", String::as_str));
                let mut row = HelpRow::new();
                row.push(left);
                row.push(&" ".repeat(column.saturating_sub(left.width()) + 2));
                row.push(right);
                row
            })
            .collect::<Vec<_>>()
    } else {
        groups
            .iter()
            .flatten()
            .map(|text| {
                let mut row = HelpRow::new();
                row.push(text);
                row
            })
            .collect()
    };
    for row in rows {
        lines.extend(row.wrap(width.max(1), style)?);
    }
    lines.push(blank_line(style));
    Ok(lines)
}

pub(super) struct PagerCapabilities {
    pub(super) editor_enabled: bool,
    pub(super) reload_enabled: bool,
    pub(super) line_navigation_enabled: bool,
    pub(super) line_number_toggle_enabled: bool,
}

pub(super) struct HelpPanel {
    columns: [Vec<String>; 3],
    column_width: usize,
}

impl HelpPanel {
    pub(super) fn new(capabilities: PagerCapabilities, keymap: &Keymap<PagerAction>) -> Self {
        let PagerCapabilities {
            editor_enabled,
            reload_enabled,
            line_navigation_enabled,
            line_number_toggle_enabled,
        } = capabilities;
        let item = |actions: &[PagerAction], description| (keymap.label(actions), description);
        let item_if = |enabled: bool, action, description| {
            let keys = if enabled {
                keymap.label(&[action])
            } else {
                String::new()
            };
            (keys, description)
        };
        let columns = [
            help_column(
                9,
                [
                    item(&[PagerAction::Up], "up"),
                    item(&[PagerAction::Down], "down"),
                    item(&[PagerAction::PageUp], "page up"),
                    item(&[PagerAction::PageDown], "page down"),
                    item(&[PagerAction::HalfPageUp], "½ page up"),
                    item(&[PagerAction::HalfPageDown], "½ page down"),
                ],
            ),
            help_column(
                9,
                [
                    item(&[PagerAction::Top], "go to top"),
                    item(
                        &[PagerAction::LineOrBottom, PagerAction::Bottom],
                        "go to bottom",
                    ),
                    item(&[PagerAction::SearchForward], "search ↓"),
                    item(&[PagerAction::SearchBackward], "search ↑"),
                    item_if(line_navigation_enabled, PagerAction::ToggleToc, "contents"),
                    item_if(
                        line_navigation_enabled,
                        PagerAction::SourceLine,
                        "source line",
                    ),
                    item_if(
                        line_number_toggle_enabled,
                        PagerAction::LineNumbers,
                        "line numbers",
                    ),
                ],
            ),
            help_column(
                8,
                [
                    item(&[PagerAction::Copy], "copy contents"),
                    item_if(editor_enabled, PagerAction::Edit, "edit document"),
                    item_if(reload_enabled, PagerAction::Reload, "reload document"),
                    item(&[PagerAction::ToggleHelp], "toggle help"),
                    ("esc".to_owned(), "close help"),
                    item(&[PagerAction::Quit], "quit"),
                ],
            ),
        ];
        let column_width = columns
            .iter()
            .flatten()
            .map(|item| item.width() + HELP_GAP)
            .fold(MIN_HELP_COLUMN_WIDTH, usize::max);
        Self {
            columns,
            column_width,
        }
    }

    pub(super) fn render(
        &self,
        width: usize,
        theme: &crate::theme::PagerTheme,
    ) -> Result<Vec<PromptLine>, PromptError> {
        let style = help_style(theme);
        let mut lines = vec![blank_line(style)];
        match width / self.column_width {
            count @ 0..3 => {
                let items = self.columns.iter().flatten().collect::<Vec<_>>();
                for items in items.chunks(count.max(1)) {
                    lines.push(self.row(items.iter().map(|item| item.as_str()), style)?);
                }
            }
            _ => {
                let row_count = self.columns.iter().map(Vec::len).max().unwrap_or(0);
                for index in 0..row_count {
                    let items = self
                        .columns
                        .iter()
                        .map(|column| column.get(index).map_or("", String::as_str));
                    lines.push(self.row(items, style)?);
                }
            }
        }
        lines.push(blank_line(style));
        Ok(lines)
    }

    fn row<'a>(
        &self,
        items: impl IntoIterator<Item = &'a str>,
        style: PromptStyle,
    ) -> Result<PromptLine, PromptError> {
        let mut row = HelpRow::new();
        for item in items {
            let padding = " ".repeat(self.column_width - item.width());
            row.push(&format!("{item}{padding}"));
        }
        row.render(style)
    }
}

fn help_column(
    min_key_width: usize,
    items: impl IntoIterator<Item = (String, &'static str)>,
) -> Vec<String> {
    let mut items = items
        .into_iter()
        .filter(|(keys, _)| !keys.is_empty())
        .collect::<Vec<_>>();
    items.sort_by_key(|(keys, _)| Reverse(keys.width()));
    let key_width = items
        .first()
        .map_or(0, |(keys, _)| keys.width() + HELP_GAP)
        .max(min_key_width);
    items
        .into_iter()
        .map(|(keys, description)| {
            let padding = " ".repeat(key_width - keys.width());
            format!("{keys}{padding}{description}")
        })
        .collect()
}

fn blank_line(style: PromptStyle) -> PromptLine {
    PromptLine::new().fill_style(style)
}

#[cfg(test)]
mod tests;
