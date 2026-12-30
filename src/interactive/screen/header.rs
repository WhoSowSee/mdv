use super::*;

const BROWSER_SPINNER_FRAMES: &[&str] = &["|", "/", "-", "\\"];
const BROWSER_SPINNER_DELAY: Duration = Duration::from_millis(16);
const BROWSER_SPINNER_INTERVAL: Duration = Duration::from_millis(100);

pub(super) fn browser_header(browser: &BrowserState, styles: &BrowserStyles) -> String {
    let count = browser.documents().len();
    if browser.filter_state() == FilterState::Editing {
        return styles.date.apply(&format!("{count} local"), styles.output);
    }

    let documents = format!("{count} documents");
    if browser.filter_state() != FilterState::Applied {
        return styles.date.apply(&documents, styles.output);
    }
    let filtered = format!("{} “{}”", browser.filtered_count(), browser.query());
    let (documents_style, filter_style) = match browser.section() {
        BrowserSection::Documents => (&styles.accent, &styles.date),
        BrowserSection::Filter => (&styles.date, &styles.accent),
    };
    format!(
        "{} {} {}",
        documents_style.apply(&documents, styles.output),
        styles.separator.apply("│", styles.output),
        filter_style.apply(&filtered, styles.output)
    )
}

pub(super) fn pagination(
    current: usize,
    pages: usize,
    width: usize,
    styles: &BrowserStyles,
) -> String {
    if pages + 6 > width {
        return styles
            .date
            .apply(&format!("{}/{}", current + 1, pages), styles.output);
    }
    (0..pages)
        .map(|page| {
            let style = if page == current {
                &styles.accent
            } else {
                &styles.separator
            };
            style.apply("•", styles.output)
        })
        .collect()
}

pub(super) fn browser_filter_cursor_x(filter_text: &str, width: u16) -> u16 {
    display_width(filter_text)
        .saturating_add(3)
        .min(width.saturating_sub(1) as usize) as u16
}

pub(super) fn browser_item_selected(browser: &BrowserState, row: usize) -> bool {
    browser.filter_state() != FilterState::Editing && row == browser.selected_index_on_page()
}

pub(super) fn browser_filter_prompt_text(text: &str, styles: &BrowserStyles) -> String {
    let (label, query) = text
        .split_once(' ')
        .map_or((text, None), |(label, query)| (label, Some(query)));
    let mut prompt = format!("   {}", styles.accent.apply(label, styles.output));
    if let Some(query) = query {
        prompt.push(' ');
        prompt.push_str(&styles.filter_input.apply(query, styles.output));
    }
    prompt
}

pub(super) fn filtered_title(
    document: &crate::interactive::discovery::DocumentEntry,
    title: &str,
    query: &str,
    style: &AnsiStyle,
    output_style: OutputStyle,
) -> String {
    if query.is_empty() || output_style.is_disabled() {
        return style.apply(title, output_style);
    }

    let indices = document.match_indices(query);
    let matched = style.clone().underline();
    let mut output = String::new();
    for (index, character) in title.chars().enumerate() {
        let style = if indices.binary_search(&index).is_ok() {
            &matched
        } else {
            style
        };
        output.push_str(&style.apply(&character.to_string(), output_style));
    }
    output
}

pub(super) fn browser_logo_line(
    loading_elapsed: Option<Duration>,
    styles: &BrowserStyles,
) -> String {
    let logo = styles.logo.apply(" MDV ", styles.output);
    let spinner = loading_elapsed
        .and_then(|elapsed| elapsed.checked_sub(BROWSER_SPINNER_DELAY))
        .map_or_else(
            || " ".to_string(),
            |elapsed| {
                let frame = (elapsed.as_millis() / BROWSER_SPINNER_INTERVAL.as_millis()) as usize
                    % BROWSER_SPINNER_FRAMES.len();
                styles
                    .accent
                    .apply(BROWSER_SPINNER_FRAMES[frame], styles.output)
            },
        );
    format!(" {spinner} {logo}")
}
