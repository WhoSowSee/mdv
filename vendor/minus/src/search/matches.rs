use super::{ANSI_REGEX, Regex, SearchMatch, SearchMode, SearchRange};

pub(super) fn row_matches<'a>(
    stripped: &'a str,
    query: &'a Regex,
    prefix: usize,
) -> impl Iterator<Item = (usize, usize, SearchRange)> + 'a {
    let offset = stripped
        .char_indices()
        .nth(prefix)
        .map_or(stripped.len(), |(byte, _)| byte);
    let text = &stripped[offset..];
    let (mut last_byte, mut last_char) = (0, 0);
    query.find_iter(text).map(move |matched| {
        let start = last_char + text[last_byte..matched.start()].chars().count();
        let end = start + matched.as_str().chars().count();
        last_byte = matched.end();
        last_char = end;
        (
            offset + matched.start(),
            offset + matched.end(),
            SearchRange { start, end },
        )
    })
}

pub(crate) fn search_ranges(line: &str, query: &Regex) -> Vec<SearchRange> {
    let text = ANSI_REGEX.replace_all(line, "");
    row_matches(&text, query, 0)
        .map(|(_, _, range)| range)
        .collect()
}

pub(crate) fn index_matches(
    lines: &[String],
    query: &Regex,
    prefix: usize,
    matches: &mut Vec<SearchMatch>,
) {
    matches.clear();
    for (row, line) in lines.iter().enumerate() {
        let text = ANSI_REGEX.replace_all(line, "");
        matches.extend(
            row_matches(&text, query, prefix).map(|(_, _, range)| SearchMatch { row, range }),
        );
    }
}

impl SearchMode {
    pub(crate) fn initial_index(self, matches: &[SearchMatch], origin: usize) -> Option<usize> {
        if matches.is_empty() {
            return None;
        }
        match self {
            Self::Forward => {
                let first = matches.partition_point(|m| m.row < origin);
                Some(if first == matches.len() { 0 } else { first })
            }
            Self::Reverse => {
                let end = matches.partition_point(|m| m.row <= origin);
                Some(if end == 0 { matches.len() - 1 } else { end - 1 })
            }
            Self::Unknown => None,
        }
    }
}

impl SearchMatch {
    pub(crate) fn viewport_start(self, origin: usize, rows: usize, height: usize) -> usize {
        if (origin..origin.saturating_add(height)).contains(&self.row) {
            origin
        } else {
            self.row.min(rows.saturating_sub(height))
        }
    }
}
