use super::{
    Binding, BrowserAction, DefaultBinding, KeyAction, KeyChord, KeyLabelStyle, Keymap, PagerAction,
};
use crate::utils::display_width;
use serde::{Deserialize, Deserializer, de};
use serde_yaml::{Mapping, Value};

const MAX_SHOWN_WIDTH: usize = 8;

#[derive(Clone, Debug, Default)]
pub(crate) struct Keybindings {
    pub(crate) pager: Keymap<PagerAction>,
    pub(crate) browser: Keymap<BrowserAction>,
}

#[derive(Default, Deserialize)]
#[serde(
    default,
    deny_unknown_fields,
    expecting = "a mapping with `pager` and `browser` sections"
)]
struct Sections {
    pager: Option<Mapping>,
    browser: Option<Mapping>,
}

impl<'de> Deserialize<'de> for Keybindings {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let sections = Option::<Sections>::deserialize(deserializer)?.unwrap_or_default();
        Ok(Self {
            pager: parse_section("pager", sections.pager).map_err(de::Error::custom)?,
            browser: parse_section("browser", sections.browser).map_err(de::Error::custom)?,
        })
    }
}

fn parse_section<A: KeyAction>(
    section: &str,
    entries: Option<Mapping>,
) -> Result<Keymap<A>, String> {
    let mut assigned = Vec::<(&DefaultBinding<A>, Vec<KeyChord>)>::new();
    for (name, value) in entries.unwrap_or_default() {
        let name = name
            .as_str()
            .ok_or_else(|| format!("{section}: action names must be strings"))?;
        let default = A::DEFAULTS
            .iter()
            .find(|default| default.name == name)
            .ok_or_else(|| {
                let names = A::DEFAULTS.iter().map(|default| default.name);
                format!(
                    "{section}: unknown action '{name}', expected one of: {}",
                    names.collect::<Vec<_>>().join(", ")
                )
            })?;
        let in_action = |error| format!("{section}.{name}: {error}");
        let Some(keys) = parse_keys(value).map_err(in_action)? else {
            continue;
        };
        for chord in &keys {
            let label = chord.label(KeyLabelStyle::Lower);
            if A::is_reserved(*chord) {
                return Err(in_action(format!("'{label}' is reserved")));
            }
            if let Some((other, _)) = assigned.iter().find(|(_, keys)| keys.contains(chord)) {
                return Err(in_action(format!(
                    "'{label}' is already assigned to '{}'",
                    other.name
                )));
            }
        }
        assigned.push((default, keys));
    }
    Ok(build_keymap(&assigned))
}

fn parse_keys(value: Value) -> Result<Option<Vec<KeyChord>>, String> {
    let values = match value {
        Value::Null => return Ok(None),
        Value::Sequence(values) => values,
        value => vec![value],
    };
    let mut keys = Vec::new();
    for value in values {
        let chord = match value {
            Value::String(key) => key.parse::<KeyChord>()?,
            Value::Number(key) => key.to_string().parse()?,
            _ => return Err("expected a key, a list of keys, or null".to_owned()),
        };
        if !keys.contains(&chord) {
            keys.push(chord);
        }
    }
    Ok(Some(keys))
}

fn build_keymap<A: KeyAction>(assigned: &[(&DefaultBinding<A>, Vec<KeyChord>)]) -> Keymap<A> {
    let is_free = |chord: &KeyChord| !assigned.iter().any(|(_, keys)| keys.contains(chord));
    let bindings = A::DEFAULTS.iter().map(|default| {
        let keys = assigned
            .iter()
            .find(|(other, _)| other.action == default.action)
            .map(|(_, keys)| keys);
        let (shown, hidden) = match keys {
            Some(keys) if keys.iter().eq(default.shown.iter().chain(default.hidden)) => {
                (default.shown.to_vec(), default.hidden.to_vec())
            }
            Some(keys) => {
                let (shown, hidden) = keys.split_at(shown_count(keys));
                (shown.to_vec(), hidden.to_vec())
            }
            None => {
                let mut shown = default.shown.to_vec();
                let mut hidden = default.hidden.to_vec();
                shown.retain(is_free);
                hidden.retain(is_free);
                if shown.is_empty() && !hidden.is_empty() {
                    shown.push(hidden.remove(0));
                }
                (shown, hidden)
            }
        };
        Binding {
            action: default.action,
            shown,
            hidden,
        }
    });
    Keymap {
        bindings: bindings.collect(),
    }
}

fn shown_count(keys: &[KeyChord]) -> usize {
    match keys {
        [first, second, ..] => {
            let width = |chord: &KeyChord| display_width(&chord.label(KeyLabelStyle::Lower));
            if width(first) + 1 + width(second) <= MAX_SHOWN_WIDTH {
                2
            } else {
                1
            }
        }
        _ => keys.len(),
    }
}
