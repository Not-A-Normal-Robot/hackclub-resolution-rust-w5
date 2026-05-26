use crate::events::GameEvent;
use crate::state::AppState;
use core::time::Duration;
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
};
use std::io::{self, Write};
use std::sync::mpsc;
use tokio::sync::watch::{self};

const POLL_DURATION: Duration = Duration::from_millis(20);

pub fn ui_thread(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
) -> io::Result<()> {
    enable_raw_mode()?;
    let mut stderr = io::stderr();
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stderr);
    let mut terminal = Terminal::new(backend)?;

    // TODO: run app
    let res = render_loop(&mut terminal, state_rx, event_tx);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;

    terminal.show_cursor()?;

    res
}

fn render_loop<W: Write>(
    terminal: &mut Terminal<CrosstermBackend<W>>,
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
) -> io::Result<()> {
    loop {
        terminal.draw(|f| render(f, state_rx))?;

        handle_events(state_rx, event_tx)?;

        let state = state_rx.borrow();
        if state.is_exiting() {
            return Ok(());
        }
    }
}

fn render(frame: &mut Frame, state_rx: &watch::Receiver<AppState>) {
    let state = state_rx.borrow();
    match &*state {
        AppState::Loading => {
            frame.render_widget("Loading...", frame.area());
        }
        AppState::InGame(gstate) => {
            frame.render_widget(format!("{gstate:?}"), frame.area());
        }
        AppState::Exiting => {
            frame.render_widget("Goodbye!", frame.area());
        }
    }
}

fn handle_events(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
) -> io::Result<()> {
    if event::poll(POLL_DURATION)? {
        let event = event::read()?;

        handle_event(state_rx, event_tx, &event);
    }

    Ok(())
}

fn handle_event(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
    event: &Event,
) {
    let state = state_rx.borrow();

    match &*state {
        AppState::Loading => {
            handle_event_loading(event_tx, event);
        }
        AppState::InGame(_gstate) => todo!(),
        AppState::Exiting => (),
    }
}

fn handle_event_loading(event_tx: &mpsc::SyncSender<GameEvent>, event: &Event) {
    if let Some(key_ev) = event.as_key_event() {
        if key_ev.code == KeyCode::Char('q') {
            let _ = event_tx.try_send(GameEvent::ExitGame);
        } else if key_ev.code == KeyCode::Char('u') {
            let _ = event_tx.try_send(GameEvent::Unused);
        }
    }
}
