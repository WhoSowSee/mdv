use super::*;

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(super) struct BrowserFile {
    accent: OptionalColorYaml,
    file_name: OptionalColorYaml,
    date: OptionalColorYaml,
    selected_date: OptionalColorYaml,
    filter_input: OptionalColorYaml,
    logo: OptionalColorYaml,
    help_key: OptionalColorYaml,
    help_label: OptionalColorYaml,
    separator: OptionalColorYaml,
    error_text: OptionalColorYaml,
    error_background: OptionalColorYaml,
}

impl BrowserFile {
    pub(super) fn resolve(&self, base: &BrowserTheme) -> BrowserTheme {
        BrowserTheme {
            accent: self.accent.resolve(base.accent.as_ref()),
            file_name: self.file_name.resolve(base.file_name.as_ref()),
            date: self.date.resolve(base.date.as_ref()),
            selected_date: self.selected_date.resolve(base.selected_date.as_ref()),
            filter_input: self.filter_input.resolve(base.filter_input.as_ref()),
            logo: self.logo.resolve(base.logo.as_ref()),
            help_key: self.help_key.resolve(base.help_key.as_ref()),
            help_label: self.help_label.resolve(base.help_label.as_ref()),
            separator: self.separator.resolve(base.separator.as_ref()),
            error_text: self.error_text.resolve(base.error_text.as_ref()),
            error_background: self
                .error_background
                .resolve(base.error_background.as_ref()),
        }
    }
}
