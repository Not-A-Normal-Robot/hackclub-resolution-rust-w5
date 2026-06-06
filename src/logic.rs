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
    mechanics::{antimatter_galaxies, dimboosts},
    state::{AppState, GameState, SaveStatus},
};

pub const DURATION_PER_TICK: Duration = Duration::from_millis(20);
pub const AUTOSAVE_WAIT_DURATION: Duration = Duration::from_secs(15);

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
            Ok(event) => handle_game_event(state_wrapper, event)?,
            Err(TryRecvError::Empty) => return ControlFlow::Continue(()),
            Err(TryRecvError::Disconnected) => return ControlFlow::Break(()),
        }
    }
}

fn handle_game_event(state_wrapper: &mut AppStateWrapper, event: GameEvent) -> ControlFlow<()> {
    if event == GameEvent::ExitGame {
        state_wrapper.state.send_modify(|s| *s = AppState::Exiting);
        return ControlFlow::Break(());
    }

    state_wrapper.state.send_modify(|state| {
        let AppState::InGame { game_state, .. } = state else {
            return;
        };

        handle_game_event_inner(game_state, event);
    });

    ControlFlow::Continue(())
}

fn handle_game_event_inner(game_state: &mut GameState, event: GameEvent) {
    match event {
        GameEvent::ExitGame => (),
        GameEvent::BuyAntimatterDimension { rank, buy_ten } => {
            if buy_ten {
                game_state.antimatter_dimensions.buy_next_ten(
                    rank,
                    &mut game_state.antimatter,
                    game_state.dimboosts,
                );
            } else {
                game_state.antimatter_dimensions.buy_one(
                    rank,
                    &mut game_state.antimatter,
                    game_state.dimboosts,
                );
            }
        }
        GameEvent::BuyTickspeed { buy_max } => {
            let bought_ad_2 = game_state.antimatter_dimensions.bought_qtys[1];
            let antimatter = &mut game_state.antimatter;
            if buy_max {
                game_state.tickspeed.buy_max(bought_ad_2, antimatter);
            } else {
                game_state.tickspeed.buy_one(bought_ad_2, antimatter);
            }
        }
        GameEvent::MaxAll => {
            let antimatter = &mut game_state.antimatter;
            let dimboosts = game_state.dimboosts;

            game_state
                .antimatter_dimensions
                .buy_max_all(antimatter, dimboosts);

            let bought_ad_2 = game_state.antimatter_dimensions.bought_qtys[1];

            game_state.tickspeed.buy_max(bought_ad_2, antimatter);
        }
        GameEvent::PerformSacrifice => {
            if game_state.antimatter_dimensions.bought_qtys[DIMENSION_COUNT - 1] == 0 {
                return;
            }

            game_state
                .sacrifice_state
                .add_to_sacrifice(game_state.antimatter_dimensions.accumulated_qtys[0]);

            for i in 0..DIMENSION_COUNT - 1 {
                game_state.antimatter_dimensions.accumulated_qtys[i] = 0.0;
            }
        }
        GameEvent::BuyDimensionBoost => {
            let (cost_rank, cost_amt) = dimboosts::cost(game_state.dimboosts);

            if game_state.antimatter_dimensions.bought_qtys[cost_rank] < cost_amt {
                return;
            }

            game_state.dimboosts += 1;
            game_state.antimatter_dimensions = GameState::STARTING_STATE.antimatter_dimensions;
            game_state.antimatter = GameState::STARTING_STATE.antimatter;
            game_state.tickspeed = GameState::STARTING_STATE.tickspeed;
            game_state.sacrifice_state = GameState::STARTING_STATE.sacrifice_state;
        }
        GameEvent::BuyAntimatterGalaxy => {
            let last_dim_cost = antimatter_galaxies::cost(game_state.antimatter_galaxies);

            if game_state.antimatter_dimensions.bought_qtys[DIMENSION_COUNT - 1] < last_dim_cost {
                return;
            }

            game_state.antimatter_galaxies += 1;
            game_state.dimboosts = GameState::STARTING_STATE.dimboosts;
            game_state.antimatter_dimensions = GameState::STARTING_STATE.antimatter_dimensions;
            game_state.antimatter = GameState::STARTING_STATE.antimatter;
            game_state.tickspeed = GameState::STARTING_STATE.tickspeed;
            game_state.sacrifice_state = GameState::STARTING_STATE.sacrifice_state;
        }
    }
}

fn tick(state_wrapper: &mut AppStateWrapper, dt: Duration) -> ControlFlow<()> {
    // DEBUG
    #[cfg(debug_assertions)]
    let dt = dt * 1000;
    let debugreminder = ();
    state_wrapper.state.send_modify(|s| match s {
        AppState::Loading => *s = tick_load(),
        AppState::InGame {
            game_state,
            save_status,
        } => {
            tick_in_game(game_state, dt);
            autosave_if_needed(game_state, save_status);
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

fn tick_in_game(game_state: &mut GameState, dt: Duration) {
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

        let generated = amount * mult * dt.as_secs_f64();

        if i == 0 {
            game_state.antimatter += generated;
        } else {
            ads.accumulated_qtys[i - 1] += generated;
        }
    }
}

fn autosave_if_needed(game_state: &mut GameState, save_status: &mut SaveStatus) {
    match save_status {
        SaveStatus::Saving { saver_thread } => {
            if !saver_thread.is_finished() {
                return;
            }

            let SaveStatus::Saving { saver_thread } = core::mem::replace(
                save_status,
                SaveStatus::Waiting {
                    last_save: Instant::now(),
                    last_save_result: Ok(()),
                },
            ) else {
                unreachable!()
            };

            let res = saver_thread
                .join()
                .map_err(|_| io::Error::other("saver thread panicked"))
                .flatten();

            *save_status = SaveStatus::Waiting {
                last_save: Instant::now(),
                last_save_result: res,
            }
        }
        SaveStatus::Waiting {
            last_save,
            last_save_result,
        } => {
            if Instant::now().duration_since(*last_save) < AUTOSAVE_WAIT_DURATION {
                return;
            }

            let state = (*game_state).clone();

            let thread = std::thread::Builder::new()
                .name("saver".into())
                .spawn(move || crate::storage::save(&state));

            match thread {
                Ok(saver_thread) => *save_status = SaveStatus::Saving { saver_thread },
                Err(e) => {
                    *last_save = Instant::now();
                    *last_save_result = Err(e);
                }
            }
        }
    }
}
