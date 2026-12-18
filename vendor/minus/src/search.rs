#![cfg_attr(docsrs, doc(cfg(feature = "search")))]
//! Regex and incremental text search.
//!
//! Previews and confirmed searches start at the same viewport row. Applications can replace the
//! activation predicate with [`Pager::set_incremental_search_condition`](crate::Pager::set_incremental_search_condition).

use crate::error::MinusError;
use crate::minus_core::utils::{LinesRowMap, display, term};
use crate::screen::Screen;
use crate::{LineNumbers, PagerState};
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    style::Attribute,
    terminal::{Clear, ClearType},
};
use regex::Regex;
use std::borrow::Cow;
#[cfg(test)]
use std::fmt;
use std::{
    convert::{TryFrom, TryInto},
    io::Write,
    sync::LazyLock,
    time::Duration,
};

mod highlight;
#[cfg(test)]
mod highlighting;
mod incremental;
mod input;
mod matches;
mod query;
#[cfg(test)]
use highlighting::highlight_line_matches;
#[cfg(test)]
use incremental::incremental_preview;
use incremental::run_incremental_search;
pub(crate) use input::fetch_input;
#[cfg(test)]
use input::{handle_key_press, open_search_input, write_search_query};
pub(crate) use matches::{index_matches, search_ranges};
pub(crate) use query::compile_query;

pub(crate) use highlight::{highlight_line_navigation_target, highlight_search_matches};

static INVERT: LazyLock<String> = LazyLock::new(|| Attribute::Reverse.to_string());
static NORMAL: LazyLock<String> = LazyLock::new(|| Attribute::NoReverse.to_string());
static ANSI_REGEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new("[\\u001b\\u009b]\\[[()#;?]*(?:[0-9]{1,4}(?:;[0-9]{0,4})*)?[0-9A-ORZcf-nqry=><]")
        .unwrap()
});

static WORD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"([\w_]+)|([-?~@#!$%^&*()-+={}\[\]:;\\|'/?<>.,"]+)|\W"#).unwrap()
});

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
#[cfg_attr(docsrs, doc(cfg(feature = "search")))]
#[allow(clippy::module_name_repetitions)]
/// Search direction.
pub enum SearchMode {
    /// Searches forward from the current page.
    Forward,
    /// Searches backward from the current page.
    Reverse,
    /// No active search.
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct SearchRange {
    pub start: usize,
    pub end: usize,
}

impl SearchRange {
    pub(crate) const fn after_skipping(self, skipped_chars: usize) -> Option<Self> {
        if self.end <= skipped_chars {
            return None;
        }
        Some(Self {
            start: self.start.saturating_sub(skipped_chars),
            end: self.end.saturating_sub(skipped_chars),
        })
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct SearchMatch {
    pub row: usize,
    pub range: SearchRange,
}

/// State supplied to the incremental-search activation predicate.
#[allow(clippy::module_name_repetitions)]
pub struct SearchOpts<'a> {
    /// Event currently being processed, if any.
    pub ev: Option<Event>,
    /// Current query.
    pub string: String,
    /// Search-input status.
    pub input_status: InputStatus,
    /// One-based character position within the query.
    pub cursor_position: usize,
    /// Active search direction.
    pub search_mode: SearchMode,
    /// Character position where each word starts in the query.
    pub word_index: Vec<usize>,
    /// Search marker selected by [`SearchMode`].
    pub search_char: char,
    pub prompt: String,
    pub rows: u16,
    /// Terminal width in columns.
    pub cols: u16,
    /// Incremental-search state, when available.
    pub incremental_search_options: Option<IncrementalSearchOpts<'a>>,
    compiled_regex: Option<Regex>,
    preview_upper_mark: Option<usize>,
    query_selected: bool,
    output_styling: bool,
}

/// Pager state captured for incremental-search previews.
pub struct IncrementalSearchOpts<'a> {
    /// Line-number configuration.
    pub line_numbers: LineNumbers,
    /// Vertical offset before search opened.
    pub initial_upper_mark: usize,
    /// Screen being searched.
    pub screen: &'a Screen,
    /// Cached map from logical lines to formatted rows.
    pub lines_to_row_map: &'a LinesRowMap,
    /// Horizontal offset before search opened.
    pub initial_left_mark: usize,
    prefix: usize,
    writable_rows: usize,
    output_styling: bool,
    color_depth: crate::ColorDepth,
    highlight_styles: crate::HighlightStyles,
}

impl<'a> From<&'a PagerState> for IncrementalSearchOpts<'a> {
    fn from(ps: &'a PagerState) -> Self {
        Self {
            line_numbers: ps.line_numbers,
            initial_upper_mark: ps.upper_mark,
            screen: &ps.screen,
            lines_to_row_map: &ps.lines_to_row_map,
            initial_left_mark: ps.left_mark,
            prefix: ps.line_number_padding(),
            writable_rows: ps.content_rows(),
            output_styling: ps.output_styling,
            color_depth: ps.color_depth,
            highlight_styles: ps.highlight_styles,
        }
    }
}

impl<'a> From<&'a PagerState> for SearchOpts<'a> {
    fn from(ps: &'a PagerState) -> Self {
        Self::for_mode(ps, ps.search_state.search_mode)
    }
}

impl<'a> SearchOpts<'a> {
    pub(crate) fn for_mode(ps: &'a PagerState, search_mode: SearchMode) -> Self {
        let prompts = ps.search_prompts.as_ref();
        let (search_char, custom_prompt) = match search_mode {
            SearchMode::Forward => ('/', prompts.map(|(forward, _)| forward)),
            SearchMode::Reverse => ('?', prompts.map(|(_, reverse)| reverse)),
            SearchMode::Unknown => unreachable!("search input requires a direction"),
        };
        let prompt = custom_prompt
            .cloned()
            .unwrap_or_else(|| search_char.to_string());
        let string = ps.search_state.last_search_query.clone();
        let cursor_position = query_end_position(&string);
        let word_index = word_start_positions(&string);
        let query_selected = !string.is_empty();
        let compiled_regex = match &ps.search_state.search_term {
            Some(active) if active.as_str() == string => Some(active.clone()),
            _ if query_selected => compile_query(&string),
            _ => None,
        };

        Self {
            ev: None,
            string,
            input_status: InputStatus::Active,
            cursor_position,
            word_index,
            prompt,
            search_char,
            rows: ps.prompt_row().try_into().unwrap(),
            cols: ps.cols.try_into().unwrap(),
            incremental_search_options: Some(IncrementalSearchOpts::from(ps)),
            compiled_regex,
            preview_upper_mark: None,
            query_selected,
            output_styling: ps.output_styling,
            search_mode,
        }
    }
}

impl SearchOpts<'_> {
    fn terminal_cursor_column(&self) -> u16 {
        let prompt_width =
            u16::try_from(unicode_width::UnicodeWidthStr::width(self.prompt.as_str()))
                .unwrap_or(u16::MAX);
        let cursor_byte_index =
            byte_index_at_character_position(&self.string, self.cursor_position);
        let query_width = u16::try_from(unicode_width::UnicodeWidthStr::width(
            &self.string[..cursor_byte_index],
        ))
        .unwrap_or(u16::MAX);
        prompt_width
            .saturating_add(query_width)
            .min(self.cols.saturating_sub(1))
    }
}

fn query_end_position(query: &str) -> usize {
    query.chars().count().saturating_add(1)
}

fn byte_index_at_character_position(query: &str, position: usize) -> usize {
    query
        .char_indices()
        .nth(position.saturating_sub(1))
        .map_or(query.len(), |(index, _)| index)
}

fn word_start_positions(query: &str) -> Vec<usize> {
    let mut byte_index = 0;
    let mut position = 1;
    WORD.find_iter(query)
        .map(|word| {
            position += query[byte_index..word.start()].chars().count();
            byte_index = word.start();
            position
        })
        .collect()
}

/// Search-input lifecycle state.
#[derive(Debug, Eq, PartialEq, Clone)]
pub enum InputStatus {
    /// Confirmed with Enter.
    Confirmed,
    /// Cancelled with Escape.
    Cancelled,
    /// Accepting input.
    Active,
}

impl InputStatus {
    /// Returns whether input has ended.
    #[must_use]
    pub const fn done(&self) -> bool {
        matches!(self, Self::Cancelled | Self::Confirmed)
    }
}

pub(crate) struct FetchInputResult {
    pub(crate) search_mode: SearchMode,
    pub(crate) string: String,
    pub(crate) compiled_regex: Option<Regex>,
    pub(crate) input_status: InputStatus,
    pub(crate) preview_upper_mark: Option<usize>,
}

impl From<SearchOpts<'_>> for FetchInputResult {
    fn from(opts: SearchOpts<'_>) -> Self {
        Self {
            search_mode: opts.search_mode,
            string: opts.string,
            compiled_regex: opts.compiled_regex,
            input_status: opts.input_status,
            preview_upper_mark: opts.preview_upper_mark,
        }
    }
}

struct IncrementalPreview<'a> {
    rows: Vec<Cow<'a, str>>,
    upper_mark: usize,
}

#[cfg(test)]
#[path = "search/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "search/incremental_tests.rs"]
mod incremental_tests;
