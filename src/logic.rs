use core::{ops::ControlFlow, time::Duration};
use std::{
    io,
    sync::{Arc, mpsc::TryRecvError},
    time::Instant,
};

use crate::{
    AppStateWrapper,
    consts::DIMENSION_COUNT,
    events::GameEvent,
    state::{AppState, GameState, SaverJH},
};

pub const DURATION_PER_TICK: Duration = Duration::from_millis(20);
pub const AUTOSAVE_WAIT_DURATION: Duration = Duration::from_mins(1);

pub fn logic_thread(state_wrapper: &mut AppStateWrapper) -> ControlFlow<()> {
    let mut prev_tick = Instant::now();
    let mut time_to_next_tick = Duration::ZERO;

    loop {
        std::thread::sleep(time_to_next_tick);
        let this_tick = Instant::now();
        let next_tick = this_tick + DURATION_PER_TICK;

        let dt = this_tick - prev_tick;

        handle_events(state_wrapper)?;
        tick(state_wrapper, dt)?;

        if state_wrapper.state.borrow().is_exiting()
            || state_wrapper.state.borrow().is_load_failed()
        {
            return ControlFlow::Break(());
        }

        prev_tick = this_tick;
        time_to_next_tick = next_tick.saturating_duration_since(Instant::now());
    }
}

fn handle_events(state_wrapper: &mut AppStateWrapper) -> ControlFlow<()> {
    // match state.event_rx.try_recv()
    loop {
        match state_wrapper.event_rx.try_recv() {
            Ok(event) => handle_event(state_wrapper, &event)?,
            Err(TryRecvError::Empty) => return ControlFlow::Continue(()),
            Err(TryRecvError::Disconnected) => return ControlFlow::Break(()),
        }
    }
}

fn handle_event(state_wrapper: &mut AppStateWrapper, event: &GameEvent) -> ControlFlow<()> {
    match event {
        GameEvent::ExitGame => {
            state_wrapper.state.send_modify(|s| *s = AppState::Exiting);
            return ControlFlow::Break(());
        }
        GameEvent::Unused => (),
    }

    ControlFlow::Continue(())
}

fn tick(state_wrapper: &mut AppStateWrapper, _dt: Duration) -> ControlFlow<()> {
    state_wrapper.state.send_modify(|s| match s {
        AppState::Loading => *s = tick_load(),
        AppState::InGame {
            game_state,
            last_save,
            saver_thread,
            last_save_result,
        } => {
            tick_in_game(game_state);
            autosave_if_needed(game_state, last_save, saver_thread, last_save_result);
        }
        AppState::LoadFailed(..) | AppState::Exiting => (),
    });

    ControlFlow::Continue(())
}

#[must_use]
fn tick_load() -> AppState {
    let res = std::thread::spawn(crate::storage::load)
        .join()
        .expect("panic while trying to load savefile");

    match res {
        Ok(gs) => AppState::new_in_game(gs.unwrap_or_default()),
        Err(e) => AppState::LoadFailed(Arc::new(e)),
    }
}

fn tick_in_game(game_state: &mut GameState) {
    #[expect(
        clippy::cast_precision_loss,
        reason = "we don't care too much about imprecision"
    )]
    let tickspeed_mult = game_state
        .tickspeed
        .total_resource_multiplier(game_state.antimatter_galaxies as f64);

    let ads = &mut game_state.antimatter_dimensions;
    for i in 0..DIMENSION_COUNT {
        let mult = ads.get_multiplier(
            i,
            tickspeed_mult,
            game_state.dimboosts,
            game_state.sacrifice_state,
        );
        let amount = ads.accumulated_qtys[i];

        let generated = amount * mult;

        if i == 0 {
            game_state.antimatter += generated;
        } else {
            ads.accumulated_qtys[i - 1] += generated;
        }
    }
}

fn autosave_if_needed(
    game_state: &mut GameState,
    last_save: &mut Instant,
    saver_thread: &mut Option<SaverJH>,
    last_save_result: &mut io::Result<()>,
) {
    if let Some(jh) = saver_thread.take() {
        if !jh.is_finished() {
            return;
        }

        let res = jh
            .join()
            .map_err(|_| io::Error::other("saver thread panicked"))
            .flatten();
        *last_save_result = res;
        *last_save = Instant::now();
        return;
    }

    if Instant::now().duration_since(*last_save) < AUTOSAVE_WAIT_DURATION {
        return;
    }

    let state = (*game_state).clone();
    let thread = std::thread::Builder::new()
        .name("saver".into())
        .spawn(move || crate::storage::save(&state));

    match thread {
        Ok(t) => *saver_thread = Some(t),
        Err(e) => {
            *last_save = Instant::now();
            *last_save_result = Err(e);
        }
    }
}
