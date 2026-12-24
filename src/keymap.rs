mod browser;
mod config;
mod key;
mod pager;
#[cfg(test)]
mod tests;

pub(crate) use browser::BrowserAction;
pub(crate) use config::Keybindings;
pub(crate) use key::{KeyChord, KeyLabelStyle};
pub(crate) use pager::PagerAction;

use std::sync::Arc;

pub(crate) trait KeyAction: Copy + Eq + 'static {
    const DEFAULTS: &'static [DefaultBinding<Self>];

    fn is_reserved(chord: KeyChord) -> bool;
}

pub(crate) struct DefaultBinding<A: 'static> {
    name: &'static str,
    action: A,
    shown: &'static [KeyChord],
    hidden: &'static [KeyChord],
}

#[derive(Debug)]
struct Binding<A> {
    action: A,
    shown: Vec<KeyChord>,
    hidden: Vec<KeyChord>,
}

#[derive(Clone, Debug)]
pub(crate) struct Keymap<A> {
    bindings: Arc<[Binding<A>]>,
}

impl<A: KeyAction> Default for Keymap<A> {
    fn default() -> Self {
        Self {
            bindings: A::DEFAULTS
                .iter()
                .map(|default| Binding {
                    action: default.action,
                    shown: default.shown.to_vec(),
                    hidden: default.hidden.to_vec(),
                })
                .collect(),
        }
    }
}

impl<A: Copy + Eq> Keymap<A> {
    pub(crate) fn action(&self, chord: KeyChord) -> Option<A> {
        self.bindings
            .iter()
            .find(|binding| binding.shown.contains(&chord) || binding.hidden.contains(&chord))
            .map(|binding| binding.action)
    }

    pub(crate) fn label(&self, actions: &[A]) -> String {
        actions
            .iter()
            .flat_map(|&action| self.shown(action))
            .take(2)
            .map(|chord| chord.label(KeyLabelStyle::Lower))
            .collect::<Vec<_>>()
            .join("/")
    }

    pub(crate) fn pair_label(
        &self,
        first: A,
        second: A,
        separator: &str,
        style: KeyLabelStyle,
    ) -> String {
        let (first, second) = (self.shown(first), self.shown(second));
        (0..first.len().max(second.len()))
            .filter_map(|index| match (first.get(index), second.get(index)) {
                (Some(&first), Some(&second)) => Some(key::pair_label(first, second, style)),
                (Some(chord), None) | (None, Some(chord)) => Some(chord.label(style)),
                (None, None) => None,
            })
            .collect::<Vec<_>>()
            .join(separator)
    }

    fn shown(&self, action: A) -> &[KeyChord] {
        self.bindings
            .iter()
            .find(|binding| binding.action == action)
            .map_or(&[], |binding| &binding.shown)
    }
}
