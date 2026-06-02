use crate::state::{AppState, SaveStatus, TabState, UiState};
use crate::{events::GameEvent, state::GameState};
use core::{ops::ControlFlow, time::Duration};
use ratatui::layout::{Margin, Rect};
use ratatui::style::Stylize;
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Tabs};
use ratatui::{
    Frame, Terminal,
    backend::CrosstermBackend,
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyModifiers},
        execute,
        terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
    },
    layout::{Constraint, Direction, Flex, Layout},
    style::Style,
    text::Text,
};
use std::io::{self, BufWriter, Write};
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
    let backend = CrosstermBackend::new(BufWriter::new(std::io::stderr()));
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
    let mut ui_state = UiState::DEFAULT;

    loop {
        terminal.draw(|f| render(f, state_rx, &ui_state))?;

        if handle_events(state_rx, event_tx)?.is_break() {
            return Ok(());
        }

        let state = state_rx.borrow();
        if state.is_exiting() {
            return Ok(());
        }
    }
}

fn render(frame: &mut Frame, state_rx: &watch::Receiver<AppState>, ui_state: &UiState) {
    let state = state_rx.borrow();
    match &*state {
        AppState::Loading => {
            frame.render_widget(
                "Loading...",
                frame
                    .area()
                    .centered(Constraint::Fill(1), Constraint::Fill(1)),
            );
        }
        AppState::LoadFailed(err) => {
            let layout = Layout::default()
                .direction(Direction::Vertical)
                .flex(Flex::Center)
                .constraints([Constraint::Min(1), Constraint::Min(1), Constraint::Min(1)])
                .split(frame.area());

            let text_style = Style::new().italic();
            let error_style = Style::new().red().bold();

            let top_text =
                Text::raw("An error occurred while loading the savefile").style(text_style);
            let error_text = Text::raw(err.to_string()).style(error_style);
            let bottom_text = Text::raw("Press Q to quit this application").style(text_style);

            frame.render_widget(top_text, layout[0]);
            frame.render_widget(error_text, layout[1]);
            frame.render_widget(bottom_text, layout[2]);
        }
        AppState::InGame {
            game_state,
            save_status,
        } => {
            // TODO: Actually render game
            render_game(frame, game_state, ui_state, save_status);
        }
        AppState::Exiting => {
            frame.render_widget(
                "Goodbye!",
                frame
                    .area()
                    .centered(Constraint::Fill(1), Constraint::Fill(1)),
            );
        }
    }
}

fn render_game(
    frame: &mut Frame,
    game_state: &GameState,
    ui_state: &UiState,
    save_status: &SaveStatus,
) {
    let tab = Tabs::new(["Dimensions", "About"])
        .style(Style::default().black().on_white())
        .select(ui_state.current_tab.into_tab_idx());

    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Fill(1), Constraint::Min(1)])
        .split(frame.area());

    let [tab_rect, main_rect, footer_rect] = [outer_layout[0], outer_layout[1], outer_layout[2]];

    frame.render_widget(tab, tab_rect);

    match ui_state.current_tab {
        TabState::Dimensions => render_game_dimensions(frame, game_state, main_rect),
        TabState::About => render_game_about(frame, main_rect),
    }

    let save_line = Line::from(save_status.to_string())
        .light_blue()
        .on_dark_gray();

    frame.render_widget(save_line, footer_rect);
}

fn render_game_dimensions(frame: &mut Frame, game_state: &GameState, mut rect: Rect) {
    rect.y = rect.y.saturating_add(1);
    rect.height = rect.height.saturating_sub(1);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            // Padding
            Constraint::Length(1),
            // AM
            Constraint::Min(1),
            // AM/s
            Constraint::Min(1),
            // Padding
            Constraint::Length(1),
            // Sacrifice
            Constraint::Min(1),
            // Padding
            Constraint::Length(1),
            Constraint::Min(2),
        ]);
}

fn render_game_about(frame: &mut Frame, rect: Rect) {
    let rect = rect.inner(Margin::new(2, 2));

    let paragraph = Paragraph::new(
        "This game is a stripped-down recreation \
        of Antimatter Dimensions and ends when you reach 1.8e308 antimatter.\n\n\
        For the full experience, play the real game! <https://ivark.github.io/AntimatterDimensions/>",
    );

    frame.render_widget(paragraph, rect);
}

fn handle_events(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
) -> io::Result<ControlFlow<()>> {
    if event::poll(POLL_DURATION)? {
        let event = event::read()?;

        if handle_event(state_rx, event_tx, &event).is_break() {
            return Ok(ControlFlow::Break(()));
        }
    }

    Ok(ControlFlow::Continue(()))
}

fn handle_event(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
    event: &Event,
) -> ControlFlow<()> {
    let state = state_rx.borrow();

    match &*state {
        AppState::Loading | AppState::LoadFailed(..) => {
            handle_quit(event_tx, event)?;
        }
        AppState::InGame { .. } => todo!(),
        AppState::Exiting => (),
    }

    ControlFlow::Continue(())
}

fn handle_quit(event_tx: &mpsc::SyncSender<GameEvent>, event: &Event) -> ControlFlow<()> {
    if let Some(key_ev) = event.as_key_event() {
        let q_pressed = key_ev.code == KeyCode::Char('q');
        let ctrl_c =
            key_ev.code == KeyCode::Char('c') && key_ev.modifiers.contains(KeyModifiers::CONTROL);

        if q_pressed || ctrl_c {
            let _ = event_tx.try_send(GameEvent::ExitGame);
            return ControlFlow::Break(());
        }
    }

    ControlFlow::Continue(())
}
