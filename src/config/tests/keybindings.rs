use super::*;
use crate::keymap::PagerAction;

fn quit_key(config_dir: &Path, extra_args: &[&str]) -> Result<String> {
    let mut args = vec![
        OsString::from("mdv"),
        OsString::from("--config-file"),
        config_dir.into(),
    ];
    args.extend(extra_args.iter().map(OsString::from));
    let (cli, matches) = parse_cli_from(args);
    let config = Config::from_cli(&cli, &matches)?;
    Ok(config.keybindings.pager.label(&[PagerAction::Quit]))
}

#[test]
fn keybindings_load_from_their_own_file() {
    let _environment = env_lock();
    let temp_dir = TempDir::new().unwrap();
    let dir = temp_dir.path();
    write_preset(dir, "reader.yaml", "name: reader\nwrap: word\n");

    std::fs::write(dir.join("keybindings.yml"), "pager: {quit: y}\n").unwrap();
    assert_eq!(quit_key(dir, &[]).unwrap(), "y");

    std::fs::write(dir.join("config.yaml"), "wrap: none\n").unwrap();
    std::fs::write(dir.join("keybindings.yaml"), "pager: {quit: x}\n").unwrap();
    assert_eq!(quit_key(dir, &[]).unwrap(), "x");
    assert_eq!(quit_key(dir, &["--preset", "reader"]).unwrap(), "x");
    assert_eq!(quit_key(dir, &["--no-config"]).unwrap(), "q");
}

#[test]
fn invalid_keybindings_name_the_file_and_setting() {
    let _environment = env_lock();
    let temp_dir = TempDir::new().unwrap();
    let path = temp_dir.path().join("keybindings.yaml");
    std::fs::write(&path, "pager: {quit: esc}\n").unwrap();

    let error = format!("{:#}", quit_key(temp_dir.path(), &[]).unwrap_err());

    assert!(error.contains(&path.display().to_string()), "{error}");
    assert!(error.contains("pager.quit: 'esc' is reserved"), "{error}");
}
