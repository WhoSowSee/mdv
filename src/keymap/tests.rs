use super::*;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

#[test]
fn chords_normalize_terminal_differences() {
    let event = |code, modifiers| KeyChord::from(KeyEvent::new(code, modifiers));
    let char = KeyCode::Char;
    let (none, shift, ctrl) = (
        KeyModifiers::NONE,
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
    );

    assert_eq!(event(char('g'), shift), event(char('G'), none));
    assert_eq!(event(char(':'), shift), event(char(':'), none));
    assert_eq!(event(char('A'), ctrl), event(char('a'), ctrl));
    assert_eq!(event(KeyCode::BackTab, shift), event(KeyCode::Tab, shift));
    assert_ne!(event(char('h'), ctrl | shift), event(char('h'), ctrl));
    assert_ne!(event(char(' '), shift), event(char(' '), none));
}

fn parse(yaml: &str) -> Result<Keybindings, String> {
    serde_yaml::from_str(yaml).map_err(|error| error.to_string())
}

fn chord(text: &str) -> KeyChord {
    text.parse().unwrap()
}

#[test]
fn assigned_keys_replace_defaults_and_leave_other_actions() {
    use PagerAction::{
        Copy, HalfPageUp, LineNumbers, Quit, Reload, ScrollRight, SearchForward, Up,
    };

    let pager = parse(
        r#"
pager:
  quit: [q, й, ctrl+q]
  scroll_right: [l, right]
  line_numbers: Ctrl+N
  copy: "/"
  up: null
  reload: []
"#,
    )
    .unwrap()
    .pager;

    for (key, expected) in [
        ("й", Some(Quit)),
        ("ctrl+q", Some(Quit)),
        ("l", Some(ScrollRight)),
        ("ctrl+n", Some(LineNumbers)),
        ("/", Some(Copy)),
        ("c", None),
        ("ctrl+f", Some(SearchForward)),
        ("k", Some(Up)),
        ("u", Some(HalfPageUp)),
        ("r", None),
    ] {
        assert_eq!(pager.action(chord(key)), expected, "{key}");
    }
    assert_eq!(pager.label(&[SearchForward]), "ctrl+f");
    assert_eq!(pager.label(&[Reload]), "");
}

#[test]
fn empty_sections_keep_defaults() {
    for yaml in ["", "# comment", "{}", "{pager: null, browser: {}}"] {
        let keybindings = parse(yaml).unwrap();
        assert_eq!(
            keybindings.pager.action(chord("q")),
            Some(PagerAction::Quit)
        );
        assert_eq!(
            keybindings.browser.action(chord("q")),
            Some(BrowserAction::Quit)
        );
    }
}

#[test]
fn key_syntax_accepts_names_modifiers_and_literal_characters() {
    for (key, equivalent) in [
        ("pgup", "PageUp"),
        ("alt+shift+down", "Shift+Alt+↓"),
        ("shift+g", "G"),
        ("ctrl+G", "ctrl+g"),
    ] {
        assert_eq!(chord(key), chord(equivalent));
    }
    for key in [
        "+",
        "ctrl++",
        "enter",
        "backspace",
        "delete",
        "f12",
        "space",
        "shift+space",
        "shift+tab",
    ] {
        assert_eq!(chord(key).label(KeyLabelStyle::Lower), key);
    }
}

#[test]
fn invalid_bindings_report_their_location() {
    for (yaml, expected) in [
        ("{other: {}}", "unknown field `other`"),
        (
            "text",
            "expected a mapping with `pager` and `browser` sections",
        ),
        ("{pager: {jump: x}}", "pager: unknown action 'jump'"),
        ("{pager: {open: x}}", "pager: unknown action 'open'"),
        ("{pager: {quit: pgupp}}", "pager.quit: unknown key 'pgupp'"),
        ("{pager: {quit: f13}}", "unknown key 'f13'"),
        ("{pager: {quit: super+q}}", "unknown modifier 'super'"),
        ("{pager: {quit: ctrl+ctrl+q}}", "repeated modifier 'ctrl'"),
        (
            "{pager: {quit: shift+1}}",
            "use the character typed with Shift",
        ),
        (
            "{pager: {quit: true}}",
            "expected a key, a list of keys, or null",
        ),
        ("{pager: {quit: esc}}", "'esc' is reserved"),
        ("{pager: {quit: 5}}", "'5' is reserved"),
        (
            "{browser: {open: ctrl+c}}",
            "browser.open: 'ctrl+c' is reserved",
        ),
        (
            "{browser: {open: o, edit: [e, o]}}",
            "browser.edit: 'o' is already assigned to 'open'",
        ),
    ] {
        let error = parse(yaml).expect_err(yaml);
        assert!(error.contains(expected), "{yaml}: {error}");
    }
}

#[test]
fn template_lists_the_default_bindings() {
    fn assert_defaults<A: KeyAction>(section: &serde_yaml::Value, keymap: &Keymap<A>) {
        let names = section
            .as_mapping()
            .unwrap()
            .keys()
            .map(|name| name.as_str().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            A::DEFAULTS
                .iter()
                .map(|default| default.name)
                .collect::<Vec<_>>()
        );
        for (default, binding) in A::DEFAULTS.iter().zip(keymap.bindings.iter()) {
            assert_eq!(binding.shown, default.shown, "{}", default.name);
            assert_eq!(binding.hidden, default.hidden, "{}", default.name);
        }
    }

    let template = include_str!("../../assets/config/keybindings.yaml");
    assert_eq!(
        template,
        include_str!("../../docs/examples/keybindings.yaml")
    );
    assert!(parse(template).is_ok());

    let example = template.replace("\n  # ", "\n  ");
    let sections = serde_yaml::from_str::<serde_yaml::Value>(&example).unwrap();
    let keybindings = parse(&example).unwrap();

    assert_defaults(&sections["pager"], &keybindings.pager);
    assert_defaults(&sections["browser"], &keybindings.browser);
}
