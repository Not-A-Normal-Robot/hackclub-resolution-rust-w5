use core::{ops::ControlFlow, time::Duration};
use std::{sync::mpsc::TryRecvError, time::Instant};

use crate::{AppStateWrapper, events::GameEvent, state::AppState};

pub const DURATION_PER_TICK: Duration = Duration::from_millis(20);

pub fn logic_thread(state: &mut AppStateWrapper) -> ControlFlow<()> {
    let mut prev_tick = Instant::now();
    let mut time_to_next_tick = Duration::ZERO;

    loop {
        std::thread::sleep(time_to_next_tick);
        let this_tick = Instant::now();
        let next_tick = this_tick + DURATION_PER_TICK;

        let dt = this_tick - prev_tick;

        tick(state, dt)?;

        prev_tick = this_tick;
        time_to_next_tick = next_tick.saturating_duration_since(Instant::now());
    }
}

fn tick(state: &mut AppStateWrapper, _dt: Duration) -> ControlFlow<()> {
    handle_events(state)?;

    ControlFlow::Continue(())
}

fn handle_events(state: &mut AppStateWrapper) -> ControlFlow<()> {
    // match state.event_rx.try_recv()
    loop {
        match state.event_rx.try_recv() {
            Ok(event) => handle_event(state, &event)?,
            Err(TryRecvError::Empty) => return ControlFlow::Continue(()),
            Err(TryRecvError::Disconnected) => return ControlFlow::Break(()),
        }
    }
}

fn handle_event(state: &mut AppStateWrapper, event: &GameEvent) -> ControlFlow<()> {
    match event {
        GameEvent::ExitGame => {
            state.ui_tx.send_modify(|s| *s = AppState::Exiting);
            return ControlFlow::Break(());
        }
        GameEvent::Unused => (),
    }

    ControlFlow::Continue(())
}
