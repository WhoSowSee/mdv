use super::*;

#[test]
#[cfg(any(feature = "dynamic_output", feature = "static_output"))]
fn set_data() {
    let mut ps = PagerState::new().unwrap();
    let ev = Command::SetData(TEST_STR.to_string());
    let mut command_queue = CommandQueue::new_zero();

    handle_event(
        ev,
        &mut ps,
        &mut command_queue,
        &Arc::new(AtomicBool::new(false)),
    )
    .unwrap();

    assert_eq!(ps.screen.formatted_lines, vec![TEST_STR.to_string()]);
}

#[test]
fn append_str() {
    let mut ps = PagerState::new().unwrap();
    let ev1 = Command::AppendData(format!("{TEST_STR}\n"));
    let ev2 = Command::AppendData(TEST_STR.to_string());
    let mut command_queue = CommandQueue::new_zero();

    handle_event(
        ev1,
        &mut ps,
        &mut command_queue,
        &Arc::new(AtomicBool::new(false)),
    )
    .unwrap();
    handle_event(
        ev2,
        &mut ps,
        &mut command_queue,
        &Arc::new(AtomicBool::new(false)),
    )
    .unwrap();
    assert_eq!(
        ps.screen.formatted_lines,
        vec![TEST_STR.to_string(), TEST_STR.to_string()]
    );
}

#[test]
#[cfg(feature = "static_output")]
fn set_run_no_overflow() {
    use crate::static_pager::OverflowPolicy;

    let mut ps = PagerState::new().unwrap();
    let mut command_queue = CommandQueue::new_zero();
    assert_eq!(ps.overflow_policy, OverflowPolicy::PageOnOverflow);

    for (force_paging, expected) in [
        (true, OverflowPolicy::AlwaysPage),
        (false, OverflowPolicy::PageOnOverflow),
    ] {
        handle_event(
            Command::SetRunNoOverflow(force_paging),
            &mut ps,
            &mut command_queue,
            &Arc::new(AtomicBool::new(false)),
        )
        .unwrap();
        assert_eq!(ps.overflow_policy, expected);
    }
}

#[test]
fn explicit_process_quit_exits_successfully() {
    use crate::{ExitStrategy, hooks::Hook};

    const CHILD_ENV: &str = "MDV_MINUS_PROCESS_QUIT_REGRESSION";
    if std::env::var_os(CHILD_ENV).is_some() {
        let pager = Pager::new();
        pager
            .add_hook(
                Hook::PostPagerExit,
                2,
                Box::new(|_| eprintln!("PostPagerExit")),
            )
            .unwrap();
        #[allow(deprecated)]
        pager.set_exit_strategy(ExitStrategy::ProcessQuit).unwrap();
        let mut state = PagerState::generate_initial_state(&pager.rx).unwrap();
        state.run_hooks(Hook::PostPagerExit);
        panic!("ProcessQuit returned to the caller");
    }

    let output = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["explicit_process_quit_exits_successfully", "--nocapture"])
        .env(CHILD_ENV, "1")
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("PostPagerExit"),
        "{output:?}"
    );
}

#[test]
fn add_exit_callback() {
    let mut ps = PagerState::new().unwrap();
    let ev = Command::AddExitCallback(Box::new(|| println!("Hello World")));
    let mut command_queue = CommandQueue::new_zero();

    handle_event(
        ev,
        &mut ps,
        &mut command_queue,
        &Arc::new(AtomicBool::new(false)),
    )
    .unwrap();
    assert_eq!(ps.exit_callbacks.len(), 1);
}
