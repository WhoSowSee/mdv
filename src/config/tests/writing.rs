use super::*;

#[test]
fn default_config_template_matches_default_settings() {
    assert_eq!(
        DEFAULT_CONFIG_TEMPLATE,
        include_str!("../../../docs/examples/config.yaml")
    );
    let config: Config =
        serde_yaml::from_str(DEFAULT_CONFIG_TEMPLATE).expect("default config template parses");

    assert_eq!(config.theme, "terminal");
    assert!(config.code_theme.is_none());
    assert!(config.cols.is_none());
    assert_eq!(config.margin, HorizontalMargins::default());
    assert_eq!(
        serde_yaml::to_value(config.margin).expect("serialize default margin"),
        serde_yaml::Value::Null
    );
    assert!(!config.smart_indent);
    assert!(!config.render_html);
    assert!(config.line_numbers.is_none());
    assert!(config.code_line_numbers.is_none());
    assert!(matches!(config.link_style, LinkStyle::Clickable));
}

#[test]
fn write_default_files_uses_init_config_path() {
    let temp_dir = TempDir::new().expect("create temp dir");
    let (cli, matches) = parse_cli_from(vec![
        OsString::from("mdv"),
        OsString::from("--init-config"),
        temp_dir.path().as_os_str().to_owned(),
    ]);

    let [config, _] = Config::write_default_files(&cli, &matches).expect("write default config");
    let expected_path = temp_dir.path().join("config.yaml");

    assert_eq!(config.path, expected_path);
    assert!(expected_path.exists());
    assert_eq!(
        std::fs::read_to_string(&expected_path).expect("read generated config"),
        DEFAULT_CONFIG_TEMPLATE
    );
}

#[test]
fn write_default_files_uses_config_file_path() {
    let temp_dir = TempDir::new().expect("create temp dir");
    let (cli, matches) = parse_cli_from(vec![
        OsString::from("mdv"),
        OsString::from("--init-config"),
        OsString::from("--config-file"),
        temp_dir.path().join("nested").as_os_str().to_owned(),
    ]);

    let [config, _] = Config::write_default_files(&cli, &matches).expect("write default config");
    let expected_path = temp_dir.path().join("nested").join("config.yaml");

    assert_eq!(config.path, expected_path);
    assert!(expected_path.exists());
}

#[test]
fn write_default_files_uses_environment_config_path() {
    let _env_lock = env_lock();
    let temp_dir = TempDir::new().expect("create temp dir");
    let _guard = EnvVarGuard::set_temp(CONFIG_FILE_ENV, temp_dir.path().as_os_str());
    let (cli, matches) =
        parse_cli_from(vec![OsString::from("mdv"), OsString::from("--init-config")]);

    let [config, _] =
        Config::write_default_files(&cli, &matches).expect("write default config from env");
    let expected_path = temp_dir.path().join("config.yaml");

    assert_eq!(config.path, expected_path);
    assert!(expected_path.exists());
}

#[test]
fn write_default_files_prefers_init_config_path_over_config_file_and_environment() {
    let _env_lock = env_lock();
    let temp_dir = TempDir::new().expect("create temp dir");
    let env_path = temp_dir.path().join("env");
    let config_file_path = temp_dir.path().join("config-file");
    let init_path = temp_dir.path().join("init");
    let _guard = EnvVarGuard::set_temp(CONFIG_FILE_ENV, env_path.as_os_str());

    let (cli, matches) = parse_cli_from(vec![
        OsString::from("mdv"),
        OsString::from("--init-config"),
        init_path.clone().into_os_string(),
        OsString::from("--config-file"),
        config_file_path.clone().into_os_string(),
    ]);

    let [config, _] = Config::write_default_files(&cli, &matches).expect("write default config");
    let expected_path = init_path.join("config.yaml");

    assert_eq!(config.path, expected_path);
    assert!(expected_path.exists());
    assert!(!config_file_path.join("config.yaml").exists());
    assert!(!env_path.join("config.yaml").exists());
}

#[test]
fn write_default_files_creates_only_the_missing_file() {
    for (existing, created) in [
        ("config.yaml", "keybindings.yaml"),
        ("config.yml", "keybindings.yaml"),
        ("keybindings.yaml", "config.yaml"),
        ("keybindings.yml", "config.yaml"),
    ] {
        let temp_dir = TempDir::new().expect("create temp dir");
        let (existing, created) = (
            temp_dir.path().join(existing),
            temp_dir.path().join(created),
        );
        std::fs::write(&existing, "# user file\n").expect("write existing file");
        let (cli, matches) = parse_cli_from(vec![
            OsString::from("mdv"),
            OsString::from("--init-config"),
            temp_dir.path().as_os_str().to_owned(),
        ]);

        let files = Config::write_default_files(&cli, &matches).expect("write missing file");

        for file in &files {
            let expected = if file.created { &created } else { &existing };
            assert_eq!(&file.path, expected);
        }
        assert!(created.exists());
        assert_eq!(std::fs::read_dir(temp_dir.path()).unwrap().count(), 2);
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "# user file\n");

        let error = Config::write_default_files(&cli, &matches).expect_err("both files exist");
        assert!(error.to_string().contains("already exist"), "{error}");
        assert_eq!(std::fs::read_to_string(&existing).unwrap(), "# user file\n");
    }
}
