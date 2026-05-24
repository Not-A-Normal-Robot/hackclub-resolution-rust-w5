use crate::events::GameEvent;
use crate::state::AppState;
use ratatui::{DefaultTerminal, Frame};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event::{DisableMouseCapture, EnableMouseCapture},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};
use std::io;
use std::sync::mpsc;
use tokio::sync::watch;

pub fn ui_thread(
    state_rx: watch::Receiver<Option<AppState>>,
    event_tx: mpsc::SyncSender<GameEvent>,
) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    // TODO: run app
    let _ = state_rx;
    let _ = event_tx;
    terminal.draw(render)?;
    std::thread::sleep(core::time::Duration::from_secs(2));

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;

    terminal.show_cursor()?;

    Ok(())
}

fn render(frame: &mut Frame) {
    frame.render_widget("hello world", frame.area());
}
