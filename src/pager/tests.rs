use super::*;
use crate::terminal::OutputStyle;
use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};
use notify::{EventKind, event::CreateKind};
use std::sync::atomic::AtomicUsize;
use tempfile::TempDir;

fn action_for(code: KeyCode, modifiers: KeyModifiers) -> Option<PagerAction> {
    pager_action(
        &Keymap::default(),
        &Event::Key(KeyEvent::new(code, modifiers)),
    )
}

#[test]
fn shortcuts_distinguish_modifiers_and_supported_layouts() {
    use PagerAction::{Copy, Edit, Reload, SearchBackward, SearchForward, ToggleHelp};

    let (none, shift) = (KeyModifiers::NONE, KeyModifiers::SHIFT);
    let (ctrl, alt) = (KeyModifiers::CONTROL, KeyModifiers::ALT);
    for (key, modifiers, expected) in [
        ('/', none, Some(SearchForward)),
        ('f', ctrl, Some(SearchForward)),
        ('а', ctrl, Some(SearchForward)),
        ('r', ctrl, Some(SearchBackward)),
        ('R', ctrl, Some(SearchBackward)),
        ('к', ctrl, Some(SearchBackward)),
        ('/', alt, Some(SearchBackward)),
        ('r', none, Some(Reload)),
        ('r', alt, None),
        ('?', none, Some(ToggleHelp)),
        ('?', shift, Some(ToggleHelp)),
        ('?', ctrl, None),
        ('c', none, Some(Copy)),
        ('c', ctrl, Some(Copy)),
        ('c', alt, None),
        ('e', none, Some(Edit)),
        ('E', shift, Some(Edit)),
        ('у', none, Some(Edit)),
        ('У', shift, Some(Edit)),
        ('e', ctrl, None),
    ] {
        assert_eq!(
            action_for(KeyCode::Char(key), modifiers),
            expected,
            "{modifiers:?} {key}"
        );
    }
}

#[test]
fn only_toc_shortcuts_repeat_and_releases_are_ignored() {
    use crossterm::event::KeyEventKind::{Release, Repeat};

    for (code, kind, expected) in [
        ('t', Repeat, Some(PagerAction::ToggleToc)),
        ('t', Release, None),
        ('j', Repeat, None),
        ('j', Release, None),
    ] {
        let key = KeyEvent::new_with_kind(KeyCode::Char(code), KeyModifiers::NONE, kind);
        assert_eq!(pager_action(&Keymap::default(), &Event::Key(key)), expected);
    }
}

#[test]
fn minus_receives_only_bound_and_reserved_keys() {
    let forwarded = |code, modifiers| {
        let event = Event::Key(KeyEvent::new(code, modifiers));
        native_event(pager_action(&Keymap::default(), &event), &event)
    };
    let native = |code| Some(Event::Key(KeyEvent::new(code, KeyModifiers::NONE)));

    assert_eq!(
        forwarded(KeyCode::Char('r'), KeyModifiers::CONTROL),
        native(KeyCode::Char('?'))
    );
    assert_eq!(
        forwarded(KeyCode::Char('d'), KeyModifiers::CONTROL),
        native(KeyCode::Char('d'))
    );
    assert_eq!(
        forwarded(KeyCode::Char('l'), KeyModifiers::NONE),
        native(KeyCode::Right)
    );
    for code in [KeyCode::Esc, KeyCode::Char('0'), KeyCode::Char('9')] {
        assert_eq!(forwarded(code, KeyModifiers::NONE), native(code));
    }
    for (code, modifiers) in [
        (KeyCode::Char('x'), KeyModifiers::NONE),
        (KeyCode::Char('q'), KeyModifiers::CONTROL),
        (KeyCode::Char('c'), KeyModifiers::NONE),
    ] {
        assert_eq!(forwarded(code, modifiers), None);
    }
}

#[test]
fn remapped_line_numbers_do_not_scroll() {
    let keybindings =
        serde_yaml::from_str::<crate::keymap::Keybindings>("pager: {line_numbers: ctrl+n}")
            .unwrap();
    let event = Event::Key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL));
    let action = pager_action(&keybindings.pager, &event);

    assert_eq!(action, Some(PagerAction::LineNumbers));
    assert_eq!(native_event(action, &event), None);
}

#[test]
fn escape_closes_help_before_forwarding() {
    let event = Event::Key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE));

    for (help_visible, expected) in [
        (true, HelpInputAction::Dismiss),
        (false, HelpInputAction::Forward),
    ] {
        assert_eq!(
            help_input_action(None, &event, help_visible, false),
            expected
        );
    }
}

#[test]
fn help_key_always_toggles_help() {
    let event = Event::Key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::SHIFT));

    for help_visible in [true, false] {
        assert_eq!(
            help_input_action(Some(PagerAction::ToggleHelp), &event, help_visible, false),
            HelpInputAction::Toggle
        );
    }
}

#[test]
fn input_prompts_close_visible_help_before_reaching_minus() {
    let event = Event::Key(KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE));
    let action = Some(PagerAction::SearchForward);

    assert_eq!(
        help_input_action(action, &event, true, true),
        HelpInputAction::DismissAndForward
    );
    assert_eq!(
        help_input_action(action, &event, false, true),
        HelpInputAction::Forward
    );
}

#[test]
fn copy_accepts_right_mouse_press_but_not_release_or_drag() {
    use crossterm::event::{MouseButton, MouseEvent, MouseEventKind};

    for (kind, expected) in [
        (MouseEventKind::Down(MouseButton::Right), true),
        (MouseEventKind::Up(MouseButton::Right), false),
        (MouseEventKind::Drag(MouseButton::Right), false),
        (MouseEventKind::Down(MouseButton::Left), false),
    ] {
        assert_eq!(
            is_right_click(&Event::Mouse(MouseEvent {
                kind,
                column: 3,
                row: 2,
                modifiers: KeyModifiers::NONE,
            })),
            expected
        );
    }
}

#[test]
fn line_number_modes_advance_from_the_active_starting_mode() {
    let cases = [
        (PagerLineNumberMode::Off, PagerLineNumberMode::Rendered),
        (PagerLineNumberMode::Rendered, PagerLineNumberMode::Source),
        (PagerLineNumberMode::Source, PagerLineNumberMode::Off),
    ];

    for (initial, expected) in cases {
        let mut document = numbered_document(initial, "initial");

        assert!(document.cycle_line_number_mode().unwrap());
        assert_eq!(document.line_number_mode(), Some(expected));
    }
}

#[test]
fn line_navigation_uses_the_mdv_source_view_for_each_active_mode() {
    let cases = [
        (
            PagerLineNumberMode::Source,
            "1 current source\n",
            LineNavigation::from_current(vec![Some(1)]),
        ),
        (
            PagerLineNumberMode::Rendered,
            "1 current rendered\n",
            LineNavigation::new("1 current source\n", vec![Some(1)], vec![Some(1)]),
        ),
        (
            PagerLineNumberMode::Off,
            "current off\n",
            LineNavigation::new("1 current source\n", vec![Some(1)], vec![Some(1)]),
        ),
    ];

    for (mode, expected_output, expected_navigation) in cases {
        let document = numbered_document(mode, "current");
        let (output, mut navigation) = document.display_snapshot().unwrap();
        navigation.as_mut().unwrap().prepare_source_view().unwrap();

        assert_eq!(output, expected_output);
        assert_eq!(navigation, Some(expected_navigation));
    }
}

#[test]
fn replacing_a_document_preserves_the_selected_line_number_mode() {
    let document = RwLock::new(numbered_document(PagerLineNumberMode::Source, "current"));

    replace_document(
        &document,
        numbered_document(PagerLineNumberMode::Off, "refreshed"),
    )
    .unwrap();

    let document = document.read().unwrap();
    assert_eq!(
        document.line_number_mode(),
        Some(PagerLineNumberMode::Source)
    );
    assert_eq!(
        document.display_snapshot().unwrap().0,
        "1 refreshed source\n"
    );
}

fn numbered_document(mode: PagerLineNumberMode, label: &str) -> PagerDocument {
    let label = label.to_owned();
    PagerDocument::from_content(
        PagerContent::LineNumbers(PagerLineNumberViews::new(
            mode,
            Arc::new(move |mode| {
                let output = match mode {
                    PagerLineNumberMode::Off => format!("{label} off\n"),
                    PagerLineNumberMode::Rendered => format!("1 {label} rendered\n"),
                    PagerLineNumberMode::Source => format!("1 {label} source\n"),
                };
                Ok(PagerDisplay::new(output, vec![Some(1)]))
            }),
        )),
        OutputStyle::Disabled,
    )
}

pub(super) fn markdown_document(width: usize) -> PagerDocument {
    let config = crate::config::Config {
        cols: Some(width),
        cols_from_cli: true,
        ..Default::default()
    };
    crate::document::render_document(
        "# Heading\n\nA paragraph with a [link](https://example.com).\n",
        &config,
        OutputStyle::Disabled,
        crate::document::RenderOptions {
            prepare_pager_views: true,
            ..Default::default()
        },
    )
    .unwrap()
    .into_pager_document()
}

#[test]
fn watcher_event_must_target_the_current_file() {
    let temp_dir = TempDir::new().unwrap();
    let current_file = temp_dir.path().join("current.md");
    let other_file = temp_dir.path().join("other.md");
    std::fs::write(&current_file, "# Current").unwrap();
    std::fs::write(&other_file, "# Other").unwrap();
    let current_target = comparable_path(&current_file).unwrap();

    let current_event =
        notify::Event::new(EventKind::Create(CreateKind::File)).add_path(current_file.clone());
    let other_event = notify::Event::new(EventKind::Create(CreateKind::File)).add_path(other_file);

    assert!(event_targets_file(&current_event, &current_target));
    assert!(!event_targets_file(&other_event, &current_target));
}

#[test]
fn pager_messages_are_single_line() {
    assert_eq!(
        single_line_message("first\nsecond\r\nthird"),
        "first second third"
    );
}

#[test]
fn active_watcher_refreshes_modified_file() {
    let temp_dir = TempDir::new().unwrap();
    let file = temp_dir.path().join("watched.md");
    std::fs::write(&file, "# Before").unwrap();
    let refresh_count = Arc::new(AtomicUsize::new(0));
    let callback_count = refresh_count.clone();
    let document = Arc::new(std::sync::RwLock::new(PagerDocument::new(
        "rendered before".to_string(),
        OutputStyle::Disabled,
    )));
    let refresh = Arc::new(move || {
        callback_count.fetch_add(1, Ordering::SeqCst);
        Ok(PagerDocument::new(
            "rendered after".to_string(),
            OutputStyle::Disabled,
        ))
    });
    let watcher = ActiveWatcher::start(&file, Pager::new(), refresh, document.clone()).unwrap();

    std::fs::write(&file, "# After").unwrap();
    let deadline = Instant::now() + Duration::from_secs(3);
    while refresh_count.load(Ordering::SeqCst) == 0 && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(20));
    }

    drop(watcher);
    assert!(refresh_count.load(Ordering::SeqCst) >= 1);
    assert_eq!(
        document.read().unwrap().display_snapshot().unwrap().0,
        "rendered after"
    );
}
