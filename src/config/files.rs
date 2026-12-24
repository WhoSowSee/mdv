use super::*;

#[derive(Debug)]
pub(crate) struct DefaultFile {
    label: &'static str,
    pub(super) path: PathBuf,
    pub(super) created: bool,
}

impl Config {
    pub(crate) fn write_default_files(cli: &Cli, matches: &ArgMatches) -> Result<[DefaultFile; 2]> {
        let dir = if let Some(Some(ref path)) = cli.init_config {
            resolve_config_dir(path)?
        } else if let Some(ref config_file) = cli.config_file
            && arg_has_user_value(matches, "config_file")
        {
            resolve_config_dir(config_file)?
        } else if let Some(env_path) = std::env::var_os(CONFIG_FILE_ENV)
            && !env_path.is_empty()
        {
            resolve_config_dir(Path::new(&env_path))?
        } else {
            default_config_dir()
                .ok_or_else(|| anyhow::anyhow!("Unable to determine user config directory"))?
        };

        std::fs::create_dir_all(&dir)?;
        let files = [
            write_missing_file(
                &dir,
                "config file",
                CONFIG_FILE_NAMES,
                DEFAULT_CONFIG_TEMPLATE,
            )?,
            write_missing_file(
                &dir,
                "key bindings file",
                KEYBINDINGS_FILE_NAMES,
                DEFAULT_KEYBINDINGS_TEMPLATE,
            )?,
        ];
        if files.iter().all(|file| !file.created) {
            anyhow::bail!(
                "Configuration files already exist: {}, {}",
                files[0].path.display(),
                files[1].path.display()
            );
        }
        Ok(files)
    }

    pub(super) fn load_config_files(cli: &Cli, matches: &ArgMatches) -> Result<Self> {
        use anyhow::Context;
        let mut config = Self::default();
        let config_paths = Self::get_config_paths(cli, matches)?;
        if let Some(first_path) = config_paths.first()
            && let Some(parent) = first_path.parent()
        {
            config.config_dir = Some(parent.to_path_buf());
        }

        if cli.no_config {
            return Ok(config);
        }

        for path in config_paths {
            if !path
                .try_exists()
                .with_context(|| format!("Failed to inspect config file: {}", path.display()))?
            {
                continue;
            }
            let file_config = Self::load_from_file(&path)?;
            config.merge_with(file_config);
            config.config_file = Some(path.clone());
            if let Some(parent) = path.parent() {
                config.config_dir = Some(parent.to_path_buf());
            }
            break;
        }

        if let Some(config_dir) = &config.config_dir {
            config.keybindings = Self::load_keybindings(config_dir)?;
        }

        Ok(config)
    }

    fn load_keybindings(config_dir: &Path) -> Result<Keybindings> {
        use anyhow::Context;

        for path in KEYBINDINGS_FILE_NAMES.map(|name| config_dir.join(name)) {
            if path.try_exists().with_context(|| {
                format!("Failed to inspect key bindings file: {}", path.display())
            })? {
                return load_yaml(&path, "key bindings");
            }
        }
        Ok(Keybindings::default())
    }

    fn get_config_paths(cli: &Cli, matches: &ArgMatches) -> Result<Vec<PathBuf>> {
        let mut paths = Vec::new();
        let mut has_explicit = false;

        if let Some(config_file) = &cli.config_file
            && arg_has_user_value(matches, "config_file")
        {
            let dir = resolve_config_dir(config_file)?;
            paths.extend(CONFIG_FILE_NAMES.map(|name| dir.join(name)));
            has_explicit = true;
        }

        if let Some(env_path) = std::env::var_os(CONFIG_FILE_ENV)
            && !env_path.is_empty()
        {
            let dir = resolve_config_dir(Path::new(&env_path))?;
            paths.extend(CONFIG_FILE_NAMES.map(|name| dir.join(name)));
            has_explicit = true;
        }

        if !has_explicit && let Some(mdv_dir) = default_config_dir() {
            paths.extend(CONFIG_FILE_NAMES.map(|name| mdv_dir.join(name)));
        }

        Ok(paths)
    }

    pub(super) fn load_from_file(path: &Path) -> Result<Self> {
        load_yaml(path, "config")
    }
}

fn write_missing_file(
    dir: &Path,
    label: &'static str,
    names: [&str; 2],
    template: &str,
) -> Result<DefaultFile> {
    let paths = names.map(|name| dir.join(name));
    for path in &paths {
        if path.try_exists()? {
            return Ok(DefaultFile {
                label,
                path: path.clone(),
                created: false,
            });
        }
    }
    let [path, _] = paths;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(template.as_bytes())?;
    Ok(DefaultFile {
        label,
        path,
        created: true,
    })
}

pub(crate) fn describe_default_files(files: &[DefaultFile; 2]) -> String {
    let (created, kept): (Vec<_>, Vec<_>) = files.iter().partition(|file| file.created);
    let created_prefix = if kept.is_empty() {
        "Created"
    } else {
        "Created only the missing"
    };
    let lines = |prefix: &str, files: Vec<&DefaultFile>| {
        files
            .iter()
            .map(|file| format!("{prefix} {}: {}\n", file.label, file.path.display()))
            .collect::<String>()
    };
    lines(created_prefix, created) + &lines("Kept the existing", kept)
}

fn load_yaml<T: serde::de::DeserializeOwned>(path: &Path, kind: &str) -> Result<T> {
    use anyhow::Context;

    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read {kind} file: {}", path.display()))?;

    serde_yaml::from_str(&content).map_err(|error| {
        anyhow::Error::from(MdvError::ConfigParseError(format!(
            "Failed to parse YAML {kind} file {}: {error}",
            path.display()
        )))
    })
}
