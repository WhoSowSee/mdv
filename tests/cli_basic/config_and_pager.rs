use super::*;

#[test]
fn test_text_highlight_background() {
    let temp_file = NamedTempFile::new().unwrap();
    fs::write(&temp_file, "Normal ==highlighted text== end.").unwrap();

    let output = mdv_cmd()
        .args(["--color", "always"])
        .arg("-c")
        .arg("80")
        .arg(temp_file.path())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    let clean = strip_ansi(&stdout);
    assert!(clean.contains("highlighted text"));
    assert!(!clean.contains("==highlighted text=="));
    assert!(stdout.contains("\u{1b}[44m"));
}

#[test]
fn test_init_config_creates_config_file_from_path() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("config.yaml");

    let output = mdv_cmd()
        .arg("--init-config")
        .arg(temp_dir.path())
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(config_path.exists());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(&config_path.display().to_string()));

    let config = fs::read_to_string(&config_path).unwrap();
    assert!(config.contains("theme: \"terminal\""));
    assert!(config.contains("link_style: \"clickable\""));

    let keybindings_path = temp_dir.path().join("keybindings.yaml");
    assert!(stdout.contains(&keybindings_path.display().to_string()));
    let keybindings = fs::read_to_string(&keybindings_path).unwrap();
    assert!(keybindings.contains("pager:") && keybindings.contains("browser:"));
}

#[test]
fn test_init_config_creates_config_file_in_current_directory() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("config.yaml");

    let output = mdv_cmd()
        .arg("--init-config")
        .arg(".")
        .current_dir(&temp_dir)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(config_path.exists());
}

#[test]
fn test_init_config_creates_config_file_from_config_file_arg() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("nested").join("config.yaml");

    let output = mdv_cmd()
        .arg("--init-config")
        .arg("--config-file")
        .arg(temp_dir.path().join("nested"))
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(config_path.exists());
}

#[test]
fn test_init_config_reports_the_missing_file_and_refuses_when_both_exist() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("config.yaml");
    let keybindings_path = temp_dir.path().join("keybindings.yaml");
    fs::write(&config_path, "theme: \"monokai\"\n").unwrap();
    let init = || {
        mdv_cmd()
            .arg("--init-config")
            .arg(temp_dir.path())
            .output()
            .unwrap()
    };

    let output = init();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        format!(
            "Created only the missing key bindings file: {}\nKept the existing config file: {}\n",
            keybindings_path.display(),
            config_path.display()
        )
    );

    let output = init();
    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("Configuration files already exist"),
        "stderr:\n{stderr}"
    );
    assert_eq!(
        fs::read_to_string(&config_path).unwrap(),
        "theme: \"monokai\"\n"
    );
}

#[test]
fn test_init_config_uses_env_config_path() {
    let temp_dir = TempDir::new().unwrap();
    let config_path = temp_dir.path().join("config.yaml");

    let output = mdv_cmd()
        .arg("--init-config")
        .env("MDV_CONFIG_PATH", temp_dir.path())
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(config_path.exists());

    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains(&config_path.display().to_string()));
}

#[test]
fn test_init_config_positional_path_overrides_config_file_arg() {
    let temp_dir = TempDir::new().unwrap();
    let config_file_path = temp_dir.path().join("config-file");
    let positional_path = temp_dir.path().join("positional");
    let positional_config = positional_path.join("config.yaml");

    let output = mdv_cmd()
        .arg("--init-config")
        .arg(&positional_path)
        .arg("--config-file")
        .arg(&config_file_path)
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(positional_config.exists());
    assert!(!config_file_path.join("config.yaml").exists());
}

#[test]
fn test_pager_mode_prints_to_stdout_when_output_is_not_a_terminal() {
    let temp_file = NamedTempFile::new().unwrap();
    fs::write(&temp_file, "# Pager output\n").unwrap();

    let output = mdv_cmd()
        .arg("--pager")
        .arg(temp_file.path())
        .output()
        .unwrap();

    assert!(output.status.success());

    let stdout = String::from_utf8(output.stdout).unwrap();
    let clean = strip_ansi(&stdout);
    assert!(clean.contains("Pager output"), "stdout:\n{}", stdout);
}

#[test]
fn builtin_pager_setup_errors_allow_retries() {
    const CHILD_ENV: &str = "MDV_TEST_PAGER_SETUP_RETRY";
    if std::env::var_os(CHILD_ENV).is_none() {
        Command::from_std(std::process::Command::new(std::env::current_exe().unwrap()))
            .arg("builtin_pager_setup_errors_allow_retries")
            .env(CHILD_ENV, "1")
            .timeout(Duration::from_secs(5))
            .assert()
            .success();
        return;
    }

    for start in [minus::dynamic_paging, minus::dynamic_paging_in_place] {
        assert!(matches!(
            start(minus::Pager::new()),
            Err(minus::MinusError::Setup(
                minus::error::SetupError::InvalidTerminal
            ))
        ));
    }
}

#[test]
fn test_invalid_mdv_pager_is_rejected_before_cli_override() {
    let output = mdv_cmd()
        .env("MDV_PAGER", "")
        .arg("--pager=builtin")
        .output()
        .unwrap();

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("environment variable MDV_PAGER"));
}

#[test]
fn test_interactive_requires_terminal_output() {
    let mut cmd = mdv_cmd();
    cmd.arg("--interactive")
        .write_stdin("# Input")
        .timeout(Duration::from_secs(2));
    cmd.assert().failure().stderr(predicate::str::contains(
        "interactive mode requires a terminal",
    ));
}
