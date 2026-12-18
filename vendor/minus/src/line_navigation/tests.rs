use super::*;

#[test]
fn mapped_replacement_preserves_source_position_and_clears_selection() {
    let mut pager = PagerState::new().unwrap();
    pager.rows = 3;
    pager.cols = 80;
    pager
        .replace_mapped_text(
            "first\nsecond\nthird\nfourth\nfifth".into(),
            Some(LineNavigation::from_current(vec![
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
            ])),
        )
        .unwrap();
    pager.upper_mark = 1;
    pager.selection = Some(crate::state::Selection {
        absolute_row: 1,
        col: 1,
    });
    pager.selection_anchor = pager.selection;
    pager.begin_line_navigation().unwrap();
    pager.finish_line_navigation(Some(2)).unwrap();
    pager.selection = Some(crate::state::Selection {
        absolute_row: 1,
        col: 1,
    });
    pager.selection_anchor = pager.selection;
    pager
        .replace_mapped_text(
            "1 first\n  continuation\n2 second\n3 third\n4 fourth\n5 fifth".into(),
            Some(LineNavigation::from_current(vec![
                Some(1),
                None,
                Some(2),
                Some(3),
                Some(4),
                Some(5),
            ])),
        )
        .unwrap();
    assert_eq!(pager.upper_mark, 2);
    assert!(pager.selection.is_none());
    assert!(pager.selection_anchor.is_none());
    assert!(!pager.line_navigation_is_active());
    assert!(pager.begin_line_navigation().unwrap());
    assert!(pager.finish_line_navigation(Some(4)).unwrap());
    assert_eq!(pager.upper_mark, 4);
}

#[test]
fn navigation_preserves_state_across_wrapped_views() {
    let mut pager = PagerState::new().unwrap();
    pager.cols = 6;
    pager.screen.orig_text = "first long line\nsecond\nthird".to_string();
    pager.screen.line_count = 3;
    pager.reformat_display().unwrap();
    pager.upper_mark = pager.lines_to_row_map.get(1).copied().unwrap();
    pager.left_mark = 4;
    pager.line_navigation = Some(LineNavigation::new(
        "1 first long line\n7 second\n9 third",
        vec![Some(1), Some(7), Some(9)],
        vec![Some(1), Some(7), Some(9)],
    ));

    assert!(pager.begin_line_navigation().unwrap());
    let target_row = pager.row_for_source_line(7, true).unwrap();
    assert_eq!(
        pager.screen.orig_text,
        "1 first long line\n7 second\n9 third"
    );
    assert_eq!(pager.left_mark, 0);
    assert!(pager.finish_line_navigation(Some(7)).unwrap());

    assert_eq!(pager.upper_mark, target_row);
    assert_eq!(pager.left_mark, 0);
    assert!(pager.line_navigation_is_active());
    assert_eq!(pager.line_navigation_position(), Some(7));
    assert!(pager.source_line_is_highlighted(target_row));

    pager.upper_mark = 0;
    assert!(pager.begin_line_navigation().unwrap());
    assert!(!pager.finish_line_navigation(None).unwrap());
    assert_eq!(
        pager.screen.orig_text,
        "1 first long line\n7 second\n9 third"
    );
    assert_eq!(pager.upper_mark, 0);
    assert_eq!(pager.line_navigation_position(), Some(7));

    assert!(pager.exit_line_navigation().unwrap());
    assert_eq!(pager.screen.orig_text, "first long line\nsecond\nthird");
    assert_eq!(pager.upper_mark, 0);
    assert_eq!(pager.left_mark, 4);
    assert!(!pager.line_navigation_is_active());
}
#[test]
fn deferred_navigation_preserves_state_on_success_and_failure() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    for fail in [false, true] {
        let count = Arc::new(AtomicUsize::new(0));
        let rendered = count.clone();
        let mut pager = PagerState::new().unwrap();
        pager.screen.orig_text = "first\nsecond".into();
        pager.screen.line_count = 2;
        pager.reformat_display().unwrap();
        pager.upper_mark = usize::from(fail);
        pager.line_navigation = Some(LineNavigation::deferred(
            vec![Some(1), Some(7)],
            Arc::new(move || {
                rendered.fetch_add(1, Ordering::SeqCst);
                if fail {
                    Err("source render failed".into())
                } else {
                    Ok(("1 first\n7 second".into(), vec![Some(1), Some(7)]))
                }
            }),
        ));
        assert!(pager.line_navigation_available());
        assert_eq!(count.load(Ordering::SeqCst), 0);
        if fail {
            assert_eq!(
                pager.begin_line_navigation().unwrap_err(),
                crate::PromptError::Layout("source render failed".into())
            );
            assert_eq!(pager.screen.orig_text, "first\nsecond");
            assert_eq!(pager.upper_mark, 1);
            assert!(pager.line_navigation_session.is_none());
        } else {
            for requested in [7, 99, 7] {
                assert!(pager.begin_line_navigation().unwrap());
                assert_eq!(pager.screen.orig_text, "1 first\n7 second");
                assert!(pager.finish_line_navigation(Some(requested)).unwrap());
                assert_eq!(pager.line_navigation_position(), Some(7));
                assert!(pager.exit_line_navigation().unwrap());
                assert_eq!(pager.screen.orig_text, "first\nsecond");
                assert_eq!(pager.upper_mark, 1);
                assert_eq!(count.load(Ordering::SeqCst), 1);
            }
        }
        assert_eq!(count.load(Ordering::SeqCst), 1);
    }
}

#[test]
fn trailing_footnote_preserves_exact_jumps_and_gaps() {
    let mut pager = PagerState::new().unwrap();
    pager.append_str("title\nbody\nend\n\nfootnote").unwrap();
    pager.line_navigation = Some(LineNavigation::from_current(vec![
        Some(1),
        Some(4),
        Some(6),
        None,
        Some(2),
    ]));

    assert!(pager.begin_line_navigation().unwrap());
    assert!(pager.finish_line_navigation(Some(4)).unwrap());
    assert_eq!(pager.upper_mark, 1);

    assert!(pager.begin_line_navigation().unwrap());
    assert!(!pager.finish_line_navigation(Some(5)).unwrap());
    assert_eq!(pager.line_navigation_position(), Some(4));
}

#[test]
fn oversized_jump_uses_wrapped_rows_in_the_source_view() {
    let mut pager = PagerState::new().unwrap();
    pager.cols = 8;
    pager.append_str("first line\nlast").unwrap();
    pager.line_navigation = Some(LineNavigation::new(
        "1 first line\n2 middle\n3 last",
        vec![Some(1), Some(3)],
        vec![Some(1), Some(2), Some(3)],
    ));

    assert!(pager.begin_line_navigation().unwrap());
    assert!(pager.finish_line_navigation(Some(99)).unwrap());
    assert_eq!(pager.line_navigation_position(), Some(3));
    assert_eq!(pager.screen.formatted_lines[pager.upper_mark], "3 last");
}

#[test]
fn unmapped_rows_cannot_be_a_line_target() {
    let mut pager = PagerState::new().unwrap();
    pager.append_str("spacing\n").unwrap();
    pager.line_navigation = Some(LineNavigation::from_current(vec![None]));
    assert!(pager.begin_line_navigation().unwrap());
    assert!(!pager.finish_line_navigation(Some(99)).unwrap());
    assert!(!pager.line_navigation_is_active());
}
