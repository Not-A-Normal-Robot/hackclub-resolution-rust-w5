use crate::consts::{
    self, ANTIMATTER_DIMENSION_NAMES, ANTIMATTER_DIMENSIONS_BUY_KEYMAP, DIMENSION_COUNT,
    ENDING_TEXT, MINIMUM_TERMINAL_SIZE,
};
use crate::mechanics::{antimatter_galaxies, dimboosts, sacrifice, tickspeed};
use crate::notation::display_number;
use crate::state::{AppState, SaveStatus, TabState, UiState};
use crate::{events::GameEvent, state::GameState};
use core::{ops::ControlFlow, time::Duration};
use ratatui::crossterm::event::KeyEvent;
use ratatui::layout::{HorizontalAlignment, Margin, Rect};
use ratatui::style::Stylize;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Cell, Paragraph, Row, Table, Tabs, Wrap};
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
    execute!(stderr, EnterAlternateScreen, EnableMouseCapture,)?;
    let backend = CrosstermBackend::new(BufWriter::new(std::io::stderr()));
    let mut terminal = Terminal::new(backend)?;

    let res = render_loop(&mut terminal, state_rx, event_tx);

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture,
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
        terminal.draw(|f| render(f, state_rx, &mut ui_state))?;

        if handle_events(state_rx, event_tx, &mut ui_state)?.is_break() {
            return Ok(());
        }

        let state = state_rx.borrow();
        if state.is_exiting() {
            return Ok(());
        }
    }
}

fn render(frame: &mut Frame, state_rx: &watch::Receiver<AppState>, ui_state: &mut UiState) {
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
    ui_state: &mut UiState,
    save_status: &SaveStatus,
) {
    let tab = Tabs::new(["Dimensions", "About"])
        .style(Style::default().black().on_white())
        .select(ui_state.current_tab.into_tab_idx());

    let outer_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(1),
            Constraint::Fill(1),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let [tab_rect, main_rect, footer_rect] = [outer_layout[0], outer_layout[1], outer_layout[2]];

    frame.render_widget(tab, tab_rect);

    match ui_state.current_tab {
        TabState::Dimensions => {
            render_game_dimensions(frame, game_state, main_rect);
        }
        TabState::About => render_game_about(frame, main_rect),
    }

    let save_line = Line::from(save_status.to_string()).black().on_light_blue();

    frame.render_widget(save_line, footer_rect);
}

fn render_game_dimensions(frame: &mut Frame, game_state: &GameState, mut rect: Rect) {
    if game_state.antimatter.is_infinite() {
        let paragraph = Paragraph::new(ENDING_TEXT).wrap(Wrap { trim: false });

        frame.render_widget(paragraph, rect);
        return;
    }

    if frame.area().width < MINIMUM_TERMINAL_SIZE.0 {
        let paragraph = Paragraph::new(format!(
            "Window too small\n\
            Current width: {}\n\
            Minimum width: {}",
            frame.area().width,
            MINIMUM_TERMINAL_SIZE.0
        ))
        .wrap(Wrap { trim: false });

        frame.render_widget(paragraph, rect);
        return;
    }

    if frame.area().height < MINIMUM_TERMINAL_SIZE.1 {
        let paragraph = Paragraph::new(format!(
            "Window too small\n\
            Current height: {}\n\
            Minimum height: {}",
            frame.area().height,
            MINIMUM_TERMINAL_SIZE.1
        ))
        .wrap(Wrap { trim: false });

        frame.render_widget(paragraph, rect);
        return;
    }

    rect.y = rect.y.saturating_add(1);
    rect.height = rect.height.saturating_sub(1);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            // AM
            Constraint::Length(4),
            // Padding
            Constraint::Length(1),
            // Tickspeed & Sacrifice
            if tickspeed::is_unlocked(game_state.antimatter_dimensions.bought_qtys[1])
                || sacrifice::is_unlocked(game_state.dimboosts)
            {
                Constraint::Length(6)
            } else {
                Constraint::Length(0)
            },
            // Max All hint
            Constraint::Length(1),
            // Antimatter Dimensions
            Constraint::Length(
                #[expect(clippy::cast_possible_truncation, reason = "max_unlocked is at most 8")]
                {
                    (1 + game_state
                        .antimatter_dimensions
                        .max_unlocked(game_state.dimboosts) as u16)
                        * 2
                },
            ),
            // Padding
            Constraint::Length(1),
            // Dimboosts & A.Galaxies
            Constraint::Min(14),
        ])
        .split(rect);

    let [
        antimatter_rect,
        _,
        ts_and_sac_rect,
        max_all_hint,
        dims_rect,
        _,
        db_and_ag_rect,
    ] = *layout
    else {
        unreachable!();
    };

    draw_antimatter(frame, game_state, antimatter_rect);
    draw_tickspeed_and_sac(frame, game_state, ts_and_sac_rect);

    frame.render_widget(Line::raw("Max All [M]").right_aligned(), max_all_hint);

    let table = Table::new(
        dimension_rows(game_state),
        [
            Constraint::Ratio(4, 10),
            Constraint::Ratio(2, 10),
            Constraint::Ratio(4, 10),
        ],
    );
    frame.render_widget(table, dims_rect);

    draw_db_and_ag(frame, game_state, db_and_ag_rect);
}

fn draw_antimatter(frame: &mut Frame, game_state: &GameState, antimatter_rect: Rect) {
    let block = Block::bordered().title("Antimatter");
    let block_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Min(1)])
        .split(block.inner(antimatter_rect));

    let am = Line::default().spans([
        Span {
            style: Style::default(),
            content: "You have ".into(),
        },
        Span {
            style: Style::default().light_red(),
            content: display_number(game_state.antimatter),
        },
        Span {
            style: Style::default(),
            content: " antimatter".into(),
        },
    ]);

    #[expect(
        clippy::cast_precision_loss,
        reason = "we don't care too much about imprecision here"
    )]
    let am_rate = game_state.antimatter_dimensions.accumulated_qtys[0]
        * game_state.antimatter_dimensions.get_multiplier(
            0,
            game_state
                .tickspeed
                .total_resource_multiplier(game_state.antimatter_galaxies as f64),
            game_state.dimboosts,
            game_state.sacrifice_state,
        );

    let am_rate = Line::default().spans([
        Span {
            style: Style::default(),
            content: "You are getting ".into(),
        },
        Span {
            style: Style::default().light_red(),
            content: display_number(am_rate),
        },
        Span {
            style: Style::default(),
            content: " antimatter per second".into(),
        },
    ]);

    frame.render_widget(block, antimatter_rect);
    frame.render_widget(am, block_layout[0]);
    frame.render_widget(am_rate, block_layout[1]);
}

fn draw_tickspeed_and_sac(frame: &mut Frame, game_state: &GameState, ts_and_sac_rect: Rect) {
    if ts_and_sac_rect.is_empty() {
        return;
    }

    let tickspeed_unlocked =
        tickspeed::is_unlocked(game_state.antimatter_dimensions.bought_qtys[1]);
    let sacrifice_unlocked = sacrifice::is_unlocked(game_state.dimboosts);

    let layout = Layout::horizontal(
        tickspeed_unlocked
            .then_some(Constraint::Fill(1))
            .into_iter()
            .chain(sacrifice_unlocked.then_some(Constraint::Fill(1))),
    );
    let layout = layout.split(ts_and_sac_rect);

    if tickspeed_unlocked {
        let ts_rect = layout[0];

        draw_tickspeed(frame, game_state, ts_rect);
    }

    if sacrifice_unlocked {
        let sac_rect = layout[usize::from(tickspeed_unlocked)];

        draw_sacrifice(frame, game_state, sac_rect);
    }
}

fn draw_tickspeed(frame: &mut Frame, game_state: &GameState, rect: Rect) {
    let block = Block::bordered().title("Tickspeed");

    let inner_rect = block.inner(rect);
    let layout = Layout::vertical([Constraint::Length(1); 4]).split(inner_rect);

    #[expect(
        clippy::cast_precision_loss,
        reason = "we don't care too much about imprecision here"
    )]
    let strength =
        tickspeed::get_tickspeed_resource_multiplier(game_state.antimatter_galaxies as f64);

    #[expect(
        clippy::cast_precision_loss,
        reason = "we don't care too much about imprecision here"
    )]
    let total_mult = game_state
        .tickspeed
        .total_resource_multiplier(game_state.antimatter_galaxies as f64);

    let cost = game_state.tickspeed.cost();

    let strength = Line {
        spans: vec![
            Span {
                content: "Strength: ".into(),
                style: Style::default(),
            },
            Span {
                content: display_number(strength),
                style: Style::default().bold(),
            },
        ],
        ..Default::default()
    };

    let total_mult = Line {
        spans: vec![
            Span {
                content: "Total Mult: ".into(),
                style: Style::default(),
            },
            Span {
                content: display_number(total_mult),
                style: Style::default().bold(),
            },
        ],
        ..Default::default()
    };

    let buyable = game_state.antimatter >= cost;

    let buy_one = Line {
        spans: vec![
            Span {
                content: "Buy 1 [Shift+T]: ".into(),
                style: if buyable {
                    Style::default().green()
                } else {
                    Style::default()
                },
            },
            Span {
                content: display_number(cost),
                style: if buyable {
                    Style::default().green().bold()
                } else {
                    Style::default().bold()
                },
            },
            Span {
                content: " AM".into(),
                style: if buyable {
                    Style::default().green()
                } else {
                    Style::default()
                },
            },
        ],
        ..Default::default()
    };

    let buy_max = Line::styled(
        "Buy Max [T]",
        if buyable {
            Style::default().green()
        } else {
            Style::default()
        },
    );

    frame.render_widget(block, rect);

    for (idx, line) in [strength, total_mult, buy_one, buy_max]
        .into_iter()
        .enumerate()
    {
        frame.render_widget(line, layout[idx]);
    }
}

fn draw_sacrifice(frame: &mut Frame, game_state: &GameState, rect: Rect) {
    let block = Block::bordered().title("Dimensional Sacrifice [S]");
    let layout =
        Layout::vertical([Constraint::Length(1), Constraint::Fill(1)]).split(block.inner(rect));

    let [cur_effect_rect, desc_rect] = *layout else {
        unreachable!()
    };

    let cur_effect = format!(
        "Current mult: ×{cur_mult}",
        cur_mult = display_number(game_state.sacrifice_state.get_multiplier())
    );

    let cur_effect = Paragraph::new(cur_effect).wrap(Wrap { trim: false });

    let any_ad8_bought = *game_state.antimatter_dimensions.bought_qtys.last().unwrap() > 0;

    let description = if any_ad8_bought {
        let mult = game_state
            .sacrifice_state
            .relative_multiplier(game_state.antimatter_dimensions.accumulated_qtys[0]);

        format!(
            "Sacrifice pre-{ad8}s for a ×{mult} boost to {ad8}s",
            mult = display_number(mult),
            ad8 = ANTIMATTER_DIMENSION_NAMES.last().unwrap(),
        )
    } else {
        format!(
            "Sacrifice disabled: no {}s",
            ANTIMATTER_DIMENSION_NAMES.last().unwrap(),
        )
    };

    let description = Paragraph::new(description).wrap(Wrap { trim: false });

    let description = if any_ad8_bought {
        description.style(Style::default().green())
    } else {
        description.style(Style::default().red())
    };

    frame.render_widget(block, rect);
    frame.render_widget(cur_effect, cur_effect_rect);
    frame.render_widget(description, desc_rect);
}

fn dimension_rows(game_state: &GameState) -> impl Iterator<Item = Row<'static>> {
    let max_unlocked = game_state
        .antimatter_dimensions
        .max_unlocked(game_state.dimboosts);

    #[expect(
        clippy::cast_precision_loss,
        reason = "we don't care too much about imprecision here"
    )]
    let tickspeed_mult = game_state
        .tickspeed
        .total_resource_multiplier(game_state.antimatter_galaxies as f64);

    let max_displayed = (max_unlocked + 1).min(DIMENSION_COUNT - 1);

    (0..=max_displayed).map(move |rank| {
        let name = Line::raw(consts::ANTIMATTER_DIMENSION_NAMES[rank]);
        let multiplier = game_state.antimatter_dimensions.get_multiplier(
            rank,
            tickspeed_mult,
            game_state.dimboosts,
            game_state.sacrifice_state,
        );
        let multiplier = Line::raw(format!(" ...x{}", display_number(multiplier)));

        let left = Cell::new(Text {
            lines: vec![name, multiplier],
            ..Default::default()
        });

        let acc = game_state.antimatter_dimensions.accumulated_qtys[rank];
        let acc = display_number(acc);
        let bought = game_state.antimatter_dimensions.bought_qtys[rank];

        let mid = Cell::new(Text {
            lines: vec![Line::raw(acc), Line::raw(format!("({bought} bought)"))],
            ..Default::default()
        });

        let cost = game_state.antimatter_dimensions.cost(rank);
        let dist_to_next_ten = (bought + 1).next_multiple_of(10) - bought;
        #[expect(clippy::cast_sign_loss, reason = "we don't want negatives")]
        #[expect(clippy::cast_possible_truncation, reason = "we already clamped it")]
        #[expect(clippy::cast_precision_loss, reason = "dist_to_next_ten is at most 10")]
        let amt_buyable = (game_state.antimatter / cost)
            .clamp(0.0, dist_to_next_ten as f64)
            .floor() as u8;

        let buy_hint = format!(
            "[{idx}]: Buy {} (F{idx} for 1)",
            amt_buyable.max(1),
            idx = rank + 1
        );
        let cost = format!(
            "Cost: {} ({}) AM",
            display_number(cost * f64::from(amt_buyable.max(1))),
            display_number(cost)
        );

        let right = Cell::new(Text {
            lines: vec![Line::raw(buy_hint), Line::raw(cost)],
            alignment: Some(HorizontalAlignment::Right),
            style: if amt_buyable == 0 {
                Style::default().dim().crossed_out()
            } else {
                Style::default().light_green().not_dim()
            },
        });

        let row = Row::new([left, mid, right]).height(2);

        if rank.is_multiple_of(2) {
            row.on_black()
        } else {
            row.light_red()
        }
    })
}

/// Draws dimboosts and antimatter galaxies
fn draw_db_and_ag(frame: &mut Frame, game_state: &GameState, rect: Rect) {
    let layout = Layout::vertical([Constraint::Fill(1); 2]).split(rect);

    let [db_rect, ag_rect] = *layout else {
        unreachable!()
    };

    draw_dimboosts(frame, game_state, db_rect);
    draw_antimatter_galaxies(frame, game_state, ag_rect);
}

fn draw_dimboosts(frame: &mut Frame, game_state: &GameState, rect: Rect) {
    let block = Block::bordered().title("Dimension Boost [D]");
    let block_inner_rect = block.inner(rect);

    let layout = Layout::vertical([
        // Purchase count
        Constraint::Length(1),
        // Requirement
        Constraint::Length(1),
        // Reward
        Constraint::Fill(1),
    ])
    .split(block_inner_rect);

    let [purchases_rect, cost_rect, reward_rect] = *layout else {
        unreachable!();
    };

    let purchases = format!("{} purchased", game_state.dimboosts);

    let (cost_rank, cost_qty) = dimboosts::cost(game_state.dimboosts);
    let buyable = game_state.antimatter_dimensions.bought_qtys[cost_rank] >= cost_qty;

    let cost = format!(
        "Requires {cost_qty} {}",
        ANTIMATTER_DIMENSION_NAMES[cost_rank]
    );
    let cost = if buyable {
        Span::styled(cost, Style::default().green())
    } else {
        Span::raw(cost)
    };

    let reward = dimboosts::get_next_reward(game_state.dimboosts);
    let reward = Paragraph::new(format!("{reward}")).wrap(Wrap { trim: false });

    frame.render_widget(block, rect);
    frame.render_widget(purchases, purchases_rect);
    frame.render_widget(cost, cost_rect);
    frame.render_widget(reward, reward_rect);
}

fn draw_antimatter_galaxies(frame: &mut Frame, game_state: &GameState, rect: Rect) {
    let block = Block::bordered().title("Antimatter Galaxies [G]");
    let block_inner_rect = block.inner(rect);

    let layout = Layout::vertical([
        // Purchase count
        Constraint::Length(1),
        // Cost
        Constraint::Length(1),
        // Reward
        Constraint::Fill(1),
    ])
    .split(block_inner_rect);

    let [purchases_rect, cost_rect, reward_rect] = *layout else {
        unreachable!();
    };

    let purchases = format!("{} purchased", game_state.antimatter_galaxies);

    let cost = antimatter_galaxies::cost(game_state.antimatter_galaxies);
    let buyable = game_state
        .antimatter_dimensions
        .bought_qtys
        .last()
        .copied()
        .unwrap()
        >= cost;

    let cost = format!(
        "Requires {cost} {}",
        ANTIMATTER_DIMENSION_NAMES.last().unwrap()
    );

    let cost = if buyable {
        Span::styled(cost, Style::default().green())
    } else {
        Span::raw(cost)
    };

    let reward = Paragraph::new(
        "Reset your dimensions and Dimension Boosts to increase the power of Tickspeed upgrades",
    )
    .wrap(Wrap { trim: false });

    frame.render_widget(block, rect);

    frame.render_widget(purchases, purchases_rect);
    frame.render_widget(cost, cost_rect);
    frame.render_widget(reward, reward_rect);
}

fn render_game_about(frame: &mut Frame, rect: Rect) {
    let rect = rect.inner(Margin::new(2, 2));

    let paragraph = Paragraph::new(
        "This game is a stripped-down recreation \
        of Antimatter Dimensions and ends when you reach 1.8e308 antimatter.\n\n\
        For the full experience, play the real game! <https://ivark.github.io/AntimatterDimensions/>",
    ).wrap(Wrap { trim: false });

    frame.render_widget(paragraph, rect);
}

fn handle_events(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
    ui_state: &mut UiState,
) -> io::Result<ControlFlow<()>> {
    if event::poll(POLL_DURATION)? {
        let event = event::read()?;

        if handle_event(state_rx, event_tx, ui_state, &event).is_break() {
            return Ok(ControlFlow::Break(()));
        }
    }

    Ok(ControlFlow::Continue(()))
}

fn handle_event(
    state_rx: &watch::Receiver<AppState>,
    event_tx: &mpsc::SyncSender<GameEvent>,
    ui_state: &mut UiState,
    event: &Event,
) -> ControlFlow<()> {
    let state = state_rx.borrow();

    match &*state {
        AppState::Loading | AppState::LoadFailed(..) => handle_loading_event(event_tx, event)?,
        AppState::InGame { .. } => handle_in_game_event(event_tx, ui_state, event)?,
        AppState::Exiting => (),
    }

    ControlFlow::Continue(())
}

fn handle_loading_event(event_tx: &mpsc::SyncSender<GameEvent>, event: &Event) -> ControlFlow<()> {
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

fn handle_in_game_event(
    event_tx: &mpsc::SyncSender<GameEvent>,
    ui_state: &mut UiState,
    event: &Event,
) -> ControlFlow<()> {
    if let Some(key_ev) = event.as_key_event() {
        handle_in_game_key_event(event_tx, ui_state, key_ev)?;
    }

    ControlFlow::Continue(())
}

fn handle_in_game_key_event(
    event_tx: &mpsc::SyncSender<GameEvent>,
    ui_state: &mut UiState,
    event: KeyEvent,
) -> ControlFlow<()> {
    // There are lots of early returns because each event
    // can only have one associated keycode.

    // TODO: Scrolling

    if event.is_release() {
        return ControlFlow::Continue(());
    }

    if event.code.is_tab() {
        ui_state.current_tab = ui_state.current_tab.next_tab();
        return ControlFlow::Continue(());
    } else if event.code.is_back_tab() {
        ui_state.current_tab = ui_state.current_tab.prev_tab();
        return ControlFlow::Continue(());
    }

    let event = match event.code {
        KeyCode::Char(c) => convert_char_to_game_event(c, event.modifiers),
        KeyCode::F(f) => convert_functionkey_to_game_event(f),
        _ => None,
    };

    if let Some(event) = event {
        let _ = event_tx.try_send(event);
        return ControlFlow::Continue(());
    }

    ControlFlow::Continue(())
}

fn convert_char_to_game_event(char: char, modifiers: KeyModifiers) -> Option<GameEvent> {
    let ctrl_down = modifiers.contains(KeyModifiers::CONTROL);

    let event = match char {
        'q' => GameEvent::ExitGame,
        'c' if ctrl_down => GameEvent::ExitGame,
        't' => GameEvent::BuyTickspeed { buy_max: true },
        'T' => GameEvent::BuyTickspeed { buy_max: false },
        's' => GameEvent::PerformSacrifice,
        'm' => GameEvent::MaxAll,
        'd' => GameEvent::BuyDimensionBoost,
        'g' => GameEvent::BuyAntimatterGalaxy,
        _ if let Some(rank) = ANTIMATTER_DIMENSIONS_BUY_KEYMAP
            .iter()
            .position(|&c| c == char) =>
        {
            GameEvent::BuyAntimatterDimension {
                rank,
                buy_ten: true,
            }
        }
        _ => return None,
    };

    Some(event)
}

fn convert_functionkey_to_game_event(f: u8) -> Option<GameEvent> {
    if (f as usize) < DIMENSION_COUNT {
        return Some(GameEvent::BuyAntimatterDimension {
            rank: usize::from(f - 1),
            buy_ten: false,
        });
    }

    None
}
