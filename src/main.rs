use std::{io, sync::mpsc, thread, time::Duration};

use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event::DisableMouseCapture,
        execute,
        terminal::{LeaveAlternateScreen, disable_raw_mode},
    },
};
use w5_antimatter_dimensions::{AppStateWrapper, logic::logic_thread, ui::ui_thread};

const GAME_EVENT_BUFFER_SIZE: usize = 128;
const THREAD_POLL_WAIT_DURATION: Duration = Duration::from_millis(250);

fn main() -> io::Result<()> {
    register_panic_hook();

    let (event_tx, event_rx) = mpsc::sync_channel(GAME_EVENT_BUFFER_SIZE);

    let mut state = AppStateWrapper::new(event_rx);
    let state_rx = state.subscribe();

    let logic_thread = std::thread::Builder::new()
        .name("logic".into())
        .spawn(move || logic_thread(&mut state))?;

    let ui_thread = std::thread::Builder::new()
        .name("ui".into())
        .spawn(move || ui_thread(&state_rx, &event_tx))?;

    let mut logic_thread = Some(logic_thread);
    let mut ui_thread = Some(ui_thread);

    loop {
        if logic_thread.is_none() && ui_thread.is_none() {
            break;
        }

        if let Some(ref jh) = logic_thread
            && jh.is_finished()
        {
            let _ = logic_thread
                .take()
                .unwrap()
                .join()
                .expect("logic thread panicked! this is a bug");
        }

        if let Some(ref jh) = ui_thread
            && jh.is_finished()
        {
            ui_thread
                .take()
                .unwrap()
                .join()
                .expect("ui thread panicked! this is a bug")?;
        }

        thread::sleep(THREAD_POLL_WAIT_DURATION);
    }

    Ok::<(), io::Error>(())
}

fn register_panic_hook() {
    let prev_hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(move |panic_info| {
        on_panic();

        prev_hook(panic_info);
    }));
}

fn on_panic() {
    let stderr = io::stderr();
    let backend = CrosstermBackend::new(stderr);
    let Ok(mut terminal) = Terminal::new(backend) else {
        return;
    };

    let _ = disable_raw_mode();

    let _ = execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
    );

    let _ = terminal.show_cursor();
}
