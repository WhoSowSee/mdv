use super::*;

pub(super) fn browser_mini_help(
    browser: &BrowserState,
    keymap: &Keymap<BrowserAction>,
    width: usize,
    styles: &BrowserStyles,
) -> String {
    let entries = if browser.filter_state() == FilterState::Applied {
        BROWSER_FILTERED_MINI_HELP
    } else {
        BROWSER_MINI_HELP
    };
    let max_width = width.saturating_sub(1);
    if max_width == 0 {
        return String::new();
    }

    let mut help = String::from("   ");
    let mut help_width = display_width(&help);
    let entries = entries
        .iter()
        .filter_map(|&entry| resolve_help_entry(browser, keymap, entry))
        .collect::<Vec<_>>();
    for (index, (key, label)) in entries.iter().enumerate() {
        let has_next = index + 1 < entries.len();
        let entry_width =
            display_width(key) + 1 + display_width(label) + if has_next { 3 } else { 0 };
        let truncation_width = usize::from(has_next);
        if help_width + entry_width + truncation_width > max_width {
            if help_width + display_width(ELLIPSIS) <= max_width {
                help.push_str(&styles.separator.apply(ELLIPSIS, styles.output));
            }
            break;
        }

        help.push_str(&styles.help_key.apply(key, styles.output));
        help.push(' ');
        help.push_str(&styles.help_label.apply(label, styles.output));
        if has_next {
            help.push(' ');
            help.push_str(&styles.separator.apply("•", styles.output));
            help.push(' ');
        }
        help_width += entry_width;
    }
    help
}

const FILTER_HELP: [(&str, &str); 3] = [
    ("enter", "confirm"),
    ("esc", "cancel"),
    ("ctrl+j/ctrl+k ↑/↓", "choose"),
];

pub(super) fn browser_filter_help(styles: &BrowserStyles) -> String {
    let mut help = String::from("   ");
    for (index, (key, label)) in FILTER_HELP.into_iter().enumerate() {
        if index > 0 {
            help.push(' ');
            help.push_str(&styles.separator.apply("•", styles.output));
            help.push(' ');
        }
        help.push_str(&styles.help_key.apply(key, styles.output));
        help.push(' ');
        help.push_str(&styles.help_label.apply(label, styles.output));
    }
    help
}

pub(super) fn browser_filter_full_help(styles: &BrowserStyles) -> Vec<String> {
    let key_width = FILTER_HELP
        .iter()
        .map(|(key, _)| display_width(key))
        .max()
        .unwrap_or(0);
    FILTER_HELP
        .into_iter()
        .map(|(key, label)| {
            format!(
                "   {}{}{}",
                styles.help_key.apply(key, styles.output),
                " ".repeat(key_width - display_width(key) + 2),
                styles.help_label.apply(label, styles.output)
            )
        })
        .collect()
}

pub(super) fn browser_full_help(
    browser: &BrowserState,
    keymap: &Keymap<BrowserAction>,
    styles: &BrowserStyles,
) -> Vec<String> {
    let rows = BROWSER_FULL_HELP_ROWS.map(|row| {
        row.map(|entry| entry.and_then(|entry| resolve_help_entry(browser, keymap, entry)))
    });
    let column_widths: [(usize, usize); 4] = std::array::from_fn(|column| {
        rows.iter().filter_map(|row| row[column].as_ref()).fold(
            (0, 0),
            |(key_width, label_width), (key, label)| {
                (
                    key_width.max(display_width(key)),
                    label_width.max(display_width(label)),
                )
            },
        )
    });

    rows.iter()
        .map(|row| {
            let last_column = row.iter().rposition(Option::is_some).unwrap_or(0);
            let mut line = String::from("   ");
            for column in 0..=last_column {
                if column > 0 {
                    line.push_str("    ");
                }
                let (key_width, label_width) = column_widths[column];
                match &row[column] {
                    Some((key, label)) => {
                        line.push_str(&styles.help_key.apply(key, styles.output));
                        line.push_str(&" ".repeat(key_width - display_width(key) + 2));
                        line.push_str(&styles.help_label.apply(label, styles.output));
                        if column < last_column {
                            line.push_str(&" ".repeat(label_width - display_width(label)));
                        }
                    }
                    None => line.push_str(&" ".repeat(key_width + 2 + label_width)),
                }
            }
            line
        })
        .collect()
}

fn resolve_help_entry(
    browser: &BrowserState,
    keymap: &Keymap<BrowserAction>,
    (keys, default_label): HelpEntry,
) -> Option<(String, &'static str)> {
    let key = match keys {
        HelpKeys::Action(action) => keymap.label(&[action]),
        HelpKeys::Pair(first, second) => {
            keymap.pair_label(first, second, " ", KeyLabelStyle::Lower)
        }
        HelpKeys::Fixed(key) => key.to_owned(),
    };
    let label = match keys {
        HelpKeys::Action(BrowserAction::ToggleIgnored) if browser.show_ignored_files() => {
            "hide ignored"
        }
        _ => default_label,
    };
    (!key.is_empty()).then_some((key, label))
}

pub(super) fn item_prefix(selected: bool, styles: &BrowserStyles) -> String {
    let gutter = if selected {
        styles.accent.apply("│", styles.output)
    } else {
        " ".to_string()
    };
    format!(" {gutter} ")
}

pub(super) fn browser_help_rows(browser: &BrowserState) -> u16 {
    if browser.filter_state() == FilterState::Editing && browser.show_full_help() {
        FILTER_HELP.len() as u16
    } else if browser.show_full_help() {
        4
    } else {
        1
    }
}

pub(super) fn browser_footer_rows(height: u16, browser: &BrowserState) -> (u16, u16) {
    let help_rows = browser_help_rows(browser);
    let help_y = height.saturating_sub(help_rows + 1);
    (help_y.saturating_sub(2), help_y)
}

pub(super) fn draw_browser_help(
    frame: &mut ScreenFrame,
    browser: &BrowserState,
    keymap: &Keymap<BrowserAction>,
    start_y: u16,
    width: usize,
    styles: &BrowserStyles,
) {
    let editing = browser.filter_state() == FilterState::Editing;
    let rows = match (editing, browser.show_full_help()) {
        (true, true) => browser_filter_full_help(styles),
        (true, false) => vec![browser_filter_help(styles)],
        (false, true) => browser_full_help(browser, keymap, styles),
        (false, false) => vec![browser_mini_help(browser, keymap, width, styles)],
    };
    for (index, row) in rows.iter().enumerate() {
        let row = truncate_styled(row, width.saturating_sub(1));
        frame.write_line(start_y + index as u16, &row);
    }
}
