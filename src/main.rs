use std::{io, sync::mpsc};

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

fn main() -> io::Result<()> {
    register_panic_hook();

    std::thread::scope(|s| {
        let (event_tx, event_rx) = mpsc::sync_channel(GAME_EVENT_BUFFER_SIZE);

        let mut state = AppStateWrapper::new(event_rx);
        let state_rx = state.subscribe();

        std::thread::Builder::new()
            .name("logic".into())
            .spawn_scoped(s, move || logic_thread(&mut state))?;

        std::thread::Builder::new()
            .name("ui".into())
            .spawn_scoped(s, move || ui_thread(&state_rx, &event_tx))?;

        Ok::<(), io::Error>(())
    })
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
        DisableMouseCapture
    );

    let _ = terminal.show_cursor();
}
