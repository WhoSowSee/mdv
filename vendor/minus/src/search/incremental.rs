use super::{
    ANSI_REGEX, Cow, IncrementalPreview, IncrementalSearchOpts, Regex, SearchMatch, SearchMode,
    SearchOpts, Write, display, highlight_search_matches, matches::row_matches,
};

fn preview_target(
    iso: &IncrementalSearchOpts<'_>,
    query: &Regex,
    mode: SearchMode,
) -> Option<(usize, SearchMatch)> {
    let rows = &iso.screen.formatted_lines;
    let origin = iso.initial_upper_mark.min(rows.len());
    let on_row = |(offset, row): (usize, usize)| {
        let text = ANSI_REGEX.replace_all(&rows[row], "");
        let mut matches = row_matches(&text, query, iso.prefix);
        let (_, _, range) = if mode == SearchMode::Reverse {
            matches.last()
        } else {
            matches.next()
        }?;
        Some((offset, SearchMatch { row, range }))
    };

    match mode {
        SearchMode::Forward => (origin..rows.len())
            .chain(0..origin)
            .enumerate()
            .skip(iso.skipped_rows)
            .find_map(on_row),
        SearchMode::Reverse => {
            let end = origin.saturating_add(1).min(rows.len());
            (0..end)
                .rev()
                .chain((end..rows.len()).rev())
                .enumerate()
                .skip(iso.skipped_rows)
                .find_map(on_row)
        }
        SearchMode::Unknown => None,
    }
}

pub(super) fn incremental_preview<'a>(
    iso: &IncrementalSearchOpts<'a>,
    query: &Regex,
    mode: SearchMode,
) -> Option<IncrementalPreview<'a>> {
    if iso.writable_rows == 0 {
        return None;
    }
    let (skipped_rows, target) = preview_target(iso, query, mode)?;
    let lines = &iso.screen.formatted_lines;
    let upper_mark = target.viewport_start(iso.initial_upper_mark, lines.len(), iso.writable_rows);
    let rows = lines[upper_mark..]
        .iter()
        .take(iso.writable_rows)
        .enumerate()
        .map(|(offset, line)| {
            let row = Cow::Borrowed(line.as_str());
            if !iso.output_styling {
                return row;
            }
            let current = (upper_mark + offset == target.row).then_some(target.range);
            highlight_search_matches(
                row,
                query,
                current,
                iso.prefix,
                iso.color_depth,
                iso.highlight_styles,
            )
        })
        .map(|row| iso.color_depth.adapt(row))
        .collect();
    Some(IncrementalPreview {
        rows,
        upper_mark,
        skipped_rows,
    })
}

pub(super) fn run_incremental_search<F, O>(
    out: &mut O,
    so: &mut SearchOpts<'_>,
    incremental_search_condition: F,
) -> crate::Result<Option<usize>>
where
    O: Write,
    F: Fn(&SearchOpts<'_>) -> bool,
{
    let query = so
        .compiled_regex
        .as_ref()
        .filter(|_| incremental_search_condition(so));
    let Some(iso) = so.incremental_search_options.as_mut() else {
        return Ok(None);
    };
    let screen = iso.screen;
    let preview = query.and_then(|query| incremental_preview(iso, query, so.search_mode));

    let (rows, upper_mark) = if let Some(preview) = preview {
        iso.skipped_rows = preview.skipped_rows;
        (preview.rows, Some(preview.upper_mark))
    } else {
        iso.skipped_rows = if query.is_some() {
            screen.formatted_lines_count()
        } else {
            0
        };
        let start = iso.initial_upper_mark.min(screen.formatted_lines.len());
        let rows = screen.formatted_lines[start..]
            .iter()
            .take(iso.writable_rows)
            .map(|line| iso.color_depth.adapt(line.as_str()))
            .collect();
        (rows, None)
    };
    display::write_search_rows(
        out,
        &rows,
        so.cols.into(),
        screen.line_wrapping,
        iso.initial_left_mark,
        iso.prefix,
    )?;
    if !iso.prompt_panel.is_empty() {
        display::start_prompt_row(out, so.rows, iso.output_styling)?;
        display::write_prompt_panel(out, iso.prompt_panel)?;
    }
    Ok(upper_mark)
}
