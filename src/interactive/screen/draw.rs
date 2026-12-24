use super::*;

pub(super) fn draw_browser(frame: &mut ScreenFrame, app: &App) -> Result<()> {
    let browser = &app.browser;
    let output_style = app.output_style;
    if browser.show_error() {
        draw_browser_error(frame, browser, app.width, app.height, output_style);
        return Ok(());
    }

    if browser.filter_state() == FilterState::Editing {
        let filter_text = truncate_plain(
            &format!("Find: {}", browser.query()),
            app.width.saturating_sub(3) as usize,
        );
        let filter = browser_filter_prompt_text(&filter_text, output_style);
        frame.write_line(1, &filter);
    } else {
        frame.write_line(
            1,
            &browser_logo_line(browser.loading_elapsed(), output_style),
        );
    }

    let header = browser_header(browser, output_style);
    frame.write_line(3, &format!("   {header}"));

    let visible = browser.visible_indices();
    let page_start = browser.page() * browser.per_page();
    let page_end = (page_start + browser.per_page()).min(visible.len());
    let available_width = app.width.saturating_sub(8) as usize;
    if page_start == page_end {
        let message = if browser.is_loaded() {
            "No files found."
        } else {
            "Looking for local files..."
        };
        frame.write_line(
            5,
            &format!(
                "   {}",
                styled(message, Some(rgb(98, 98, 98)), None, false, output_style)
            ),
        );
    } else {
        for (row, document_index) in visible[page_start..page_end].iter().enumerate() {
            let document = &browser.documents()[*document_index];
            let y = 5 + (row * 3) as u16;
            let selected = browser_item_selected(browser, row);
            let title_color = if selected {
                BROWSER_ACCENT
            } else {
                rgb(221, 221, 221)
            };
            let date_color = if selected {
                BROWSER_SELECTED_DATE
            } else {
                rgb(98, 98, 98)
            };
            let title = truncate_plain(&sanitize_display(&document.relative_path), available_width);
            let title = if browser.filter_state() == FilterState::Editing
                || browser.section() == BrowserSection::Filter
            {
                filtered_title(document, &title, browser.query(), title_color, output_style)
            } else {
                styled(&title, Some(title_color), None, false, output_style)
            };
            let date_text = relative_time(document.modified)?;
            let date = styled(&date_text, Some(date_color), None, false, output_style);
            let prefix = item_prefix(selected, output_style);
            frame.write_line(y, &format!("{prefix}{title}"));
            frame.write_line(y + 1, &format!("{prefix}{date}"));
        }
    }

    let (pagination_y, help_y) = browser_footer_rows(app.height, browser);
    if browser.page_count() > 1 {
        frame.write_line(
            pagination_y,
            &format!(
                "   {}",
                pagination(browser, app.width as usize, output_style)
            ),
        );
    }
    draw_browser_help(
        frame,
        browser,
        &app.keymap,
        help_y,
        app.width as usize,
        output_style,
    );
    if browser.filter_state() == FilterState::Editing {
        let filter_text = truncate_plain(
            &format!("Find: {}", browser.query()),
            app.width.saturating_sub(3) as usize,
        );
        frame.show_cursor_at(browser_filter_cursor_x(&filter_text, app.width), 1);
    }
    Ok(())
}

pub(super) fn draw_browser_error(
    frame: &mut ScreenFrame,
    browser: &BrowserState,
    width: u16,
    height: u16,
    output_style: OutputStyle,
) {
    let title = styled(
        " ERROR ",
        Some(rgb(255, 253, 245)),
        Some(rgb(237, 86, 122)),
        false,
        output_style,
    );
    frame.write_line(1, &format!("   {title}"));
    for (index, error) in browser
        .errors()
        .iter()
        .take(height.saturating_sub(6) as usize)
        .enumerate()
    {
        let error = truncate_plain(&sanitize_display(error), width.saturating_sub(6) as usize);
        frame.write_line(3 + index as u16, &format!("   {error}"));
    }
    let prompt = styled(
        "press any key to return",
        Some(rgb(92, 92, 92)),
        None,
        false,
        output_style,
    );
    frame.write_line(height.saturating_sub(2), &format!("   {prompt}"));
}
