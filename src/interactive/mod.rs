mod app;
pub(crate) mod browser;
pub(crate) mod discovery;
pub(crate) mod screen;

use crate::config::Config;
use crate::editor::EditorCommand;
use crate::pager::{self, PagerBackend, PagerScreen, RefreshCallback};
use crate::terminal::OutputStyle;
use anyhow::{Result, anyhow, ensure};
use app::{App, AppAction};
use crossterm::event::{self, Event};
use screen::{BrowserStyles, TerminalSession};
use std::io::{IsTerminal, Read};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

const MAX_FRAMES_PER_SECOND: u64 = 120;
const FRAME_INTERVAL: Duration = Duration::from_nanos(1_000_000_000 / MAX_FRAMES_PER_SECOND);

#[derive(Debug, Clone, Eq, PartialEq)]
pub(crate) enum InteractiveTarget {
    Directory(PathBuf),
    File(PathBuf),
    Stdin,
}

pub(crate) struct InteractiveOptions {
    pub(crate) requested: bool,
    pub(crate) pager_requested: bool,
    pub(crate) stdin_is_terminal: bool,
    pub(crate) stdout_is_terminal: bool,
}

pub(crate) fn select_interactive_target(
    filename: Option<&str>,
    options: InteractiveOptions,
) -> Result<Option<InteractiveTarget>> {
    let InteractiveOptions {
        requested,
        pager_requested,
        stdin_is_terminal,
        stdout_is_terminal,
    } = options;
    if pager_requested {
        return Ok(None);
    }

    let target = match filename {
        Some("-") if requested => Some(InteractiveTarget::Stdin),
        Some("-") => None,
        Some(filename) => {
            let path = PathBuf::from(filename);
            match std::fs::metadata(&path) {
                Ok(metadata) if metadata.is_dir() => {
                    Some(InteractiveTarget::Directory(path.canonicalize()?))
                }
                Ok(_) if requested => Some(InteractiveTarget::File(path.canonicalize()?)),
                Err(_) if requested => Some(InteractiveTarget::File(path)),
                Ok(_) | Err(_) => None,
            }
        }
        None if stdin_is_terminal && (requested || stdout_is_terminal) => {
            Some(InteractiveTarget::Directory(std::env::current_dir()?))
        }
        None if requested => Some(InteractiveTarget::Stdin),
        None => None,
    };

    Ok(target)
}

pub(crate) fn run(
    target: InteractiveTarget,
    config: Config,
    output_style: OutputStyle,
    pager_backend: PagerBackend,
) -> Result<()> {
    ensure!(
        std::io::stdout().is_terminal(),
        "interactive mode requires a terminal"
    );
    let root = match target {
        InteractiveTarget::Directory(root) => root,
        InteractiveTarget::File(path) => {
            return open_file_in_pager(
                path,
                &config,
                output_style,
                PagerScreen::Alternate,
                &pager_backend,
            );
        }
        InteractiveTarget::Stdin => {
            let mut source = String::new();
            std::io::stdin().read_to_string(&mut source)?;
            crate::strip_leading_bom(&mut source);
            return open_source_in_pager(source, &config, output_style, &pager_backend);
        }
    };
    let (width, height) = crossterm::terminal::size()?;
    let palette = crate::renderer::terminal::configured_theme(&config)?.browser;
    let mut app = App::new(
        root,
        config.keybindings.browser.clone(),
        BrowserStyles::new(palette, output_style),
        width,
        height,
    );
    let mut terminal = TerminalSession::enter()?;
    let mut next_frame = Instant::now();
    let mut redraw_pending = true;

    loop {
        let was_loading = app.is_loading();
        app.tick();
        redraw_pending |= was_loading;

        let now = Instant::now();
        if redraw_pending && now >= next_frame {
            terminal.draw(&app)?;
            redraw_pending = false;
            next_frame = Instant::now() + FRAME_INTERVAL;
        }

        let terminal_event = if app.is_loading() || redraw_pending {
            let timeout = next_frame.saturating_duration_since(Instant::now());
            if !event::poll(timeout)? {
                continue;
            }
            event::read()?
        } else {
            event::read()?
        };
        redraw_pending = true;
        let action = match terminal_event {
            Event::Key(key) => app.handle_key(key),
            Event::Mouse(mouse) => {
                app.handle_mouse(mouse);
                AppAction::None
            }
            Event::Resize(width, height) => {
                app.resize(width, height);
                AppAction::None
            }
            Event::Paste(text) => {
                app.handle_paste(&text);
                AppAction::None
            }
            Event::FocusGained | Event::FocusLost => AppAction::None,
        };

        match action {
            AppAction::None => {}
            AppAction::Quit => return Ok(()),
            AppAction::OpenPager(path) => {
                let builtin_pager = pager_backend.is_builtin();
                let screen = if builtin_pager {
                    terminal.pause_for_pager()?;
                    PagerScreen::InPlace
                } else {
                    terminal.suspend()?;
                    PagerScreen::Alternate
                };
                let result =
                    open_file_in_pager(path, &config, output_style, screen, &pager_backend);
                if builtin_pager {
                    terminal.resume_after_pager()?;
                } else {
                    terminal.resume()?;
                }
                app.after_pager(result);
            }
            AppAction::OpenEditor(path) => {
                terminal.suspend()?;
                let result = match EditorCommand::from_env() {
                    Ok(Some(editor)) => editor.open(&path).map_err(anyhow::Error::from),
                    Ok(None) => Err(anyhow!("MDV_EDITOR or EDITOR is not set")),
                    Err(error) => Err(error),
                };
                terminal.resume()?;
                app.after_editor(result);
            }
            AppAction::Suspend => suspend_process(&mut terminal)?,
        }
    }
}

fn open_file_in_pager(
    path: PathBuf,
    config: &Config,
    output_style: OutputStyle,
    screen: PagerScreen,
    pager_backend: &PagerBackend,
) -> Result<()> {
    let builtin_pager = pager_backend.is_builtin();
    let document = crate::render_document_file(
        &path,
        config,
        false,
        false,
        None,
        output_style,
        builtin_pager,
    )?;
    let refresh = builtin_pager.then(|| {
        let refresh_path = path.clone();
        let refresh_config = config.clone();
        Arc::new(move || {
            crate::render_document_file(
                &refresh_path,
                &refresh_config,
                false,
                false,
                None,
                output_style,
                true,
            )
        }) as RefreshCallback
    });
    pager::page(
        document,
        Some(path),
        refresh,
        screen,
        config.keybindings.pager.clone(),
        pager_backend,
    )
}

fn open_source_in_pager(
    source: String,
    config: &Config,
    output_style: OutputStyle,
    pager_backend: &PagerBackend,
) -> Result<()> {
    let rendered = crate::render_document(
        &source,
        config,
        output_style,
        crate::RenderOptions {
            add_leading_blank: true,
            prepare_pager_views: pager_backend.is_builtin(),
            ..crate::RenderOptions::default()
        },
    )?;
    pager::page(
        rendered.into_pager_document(),
        None,
        None,
        PagerScreen::Alternate,
        config.keybindings.pager.clone(),
        pager_backend,
    )
}

#[cfg(unix)]
fn suspend_process(terminal: &mut TerminalSession) -> Result<()> {
    terminal.suspend()?;
    // SAFETY: SIGTSTP targets the current process and resumes through the controlling shell.
    let result = unsafe { libc::raise(libc::SIGTSTP) };
    terminal.resume()?;
    if result != 0 {
        return Err(std::io::Error::last_os_error().into());
    }
    Ok(())
}

#[cfg(windows)]
fn suspend_process(_terminal: &mut TerminalSession) -> Result<()> {
    Ok(())
}
