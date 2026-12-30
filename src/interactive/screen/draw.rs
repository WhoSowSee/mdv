use super::*;

pub(super) fn draw_browser(frame: &mut ScreenFrame, app: &App) -> Result<()> {
    let browser = &app.browser;
    let styles = &app.styles;
    if browser.show_error() {
        draw_browser_error(frame, browser, app.width, app.height, styles);
        return Ok(());
    }

    let editing = browser.filter_state() == FilterState::Editing;
    if editing {
        let filter_text = truncate_plain(
            &format!("Find: {}", browser.query()),
            app.width.saturating_sub(3) as usize,
        );
        let filter = browser_filter_prompt_text(&filter_text, styles);
        frame.write_line(1, &filter);
        frame.show_cursor_at(browser_filter_cursor_x(&filter_text, app.width), 1);
    } else {
        frame.write_line(1, &browser_logo_line(browser.loading_elapsed(), styles));
    }

    let header = browser_header(browser, styles);
    frame.write_line(3, &format!("   {header}"));

    let visible = browser.visible_indices();
    let page = browser.page();
    let per_page = browser.per_page();
    let page_start = page * per_page;
    let page_end = (page_start + per_page).min(visible.len());
    let available_width = app.width.saturating_sub(8) as usize;
    if page_start == page_end {
        let message = if browser.is_loaded() {
            "No files found."
        } else {
            "Looking for local files..."
        };
        frame.write_line(
            5,
            &format!("   {}", styles.date.apply(message, styles.output)),
        );
    } else {
        let query = if editing || browser.section() == BrowserSection::Filter {
            browser.query()
        } else {
            ""
        };
        for (row, document_index) in visible[page_start..page_end].iter().enumerate() {
            let document = &browser.documents()[*document_index];
            let y = 5 + (row * 3) as u16;
            let selected = browser_item_selected(browser, row);
            let (title_style, date_style) = if selected {
                (&styles.accent, &styles.selected_date)
            } else {
                (&styles.file_name, &styles.date)
            };
            let title = truncate_plain(&sanitize_display(&document.relative_path), available_width);
            let title = filtered_title(document, &title, query, title_style, styles.output);
            let date_text = relative_time(document.modified)?;
            let date = date_style.apply(&date_text, styles.output);
            let prefix = item_prefix(selected, styles);
            frame.write_line(y, &format!("{prefix}{title}"));
            frame.write_line(y + 1, &format!("{prefix}{date}"));
        }
    }

    let (pagination_y, help_y) = browser_footer_rows(app.height, browser);
    let pages = browser.page_count();
    if pages > 1 {
        frame.write_line(
            pagination_y,
            &format!("   {}", pagination(page, pages, app.width as usize, styles)),
        );
    }
    draw_browser_help(
        frame,
        browser,
        &app.keymap,
        help_y,
        app.width as usize,
        styles,
    );
    Ok(())
}

fn draw_browser_error(
    frame: &mut ScreenFrame,
    browser: &BrowserState,
    width: u16,
    height: u16,
    styles: &BrowserStyles,
) {
    let title = styles.error.apply(" ERROR ", styles.output);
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
    let prompt = styles
        .help_label
        .apply("press any key to return", styles.output);
    frame.write_line(height.saturating_sub(2), &format!("   {prompt}"));
}
