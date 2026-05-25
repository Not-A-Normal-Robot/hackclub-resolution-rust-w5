use std::{io, sync::mpsc};

use w5_antimatter_dimensions::{AppStateWrapper, logic::logic_thread, ui::ui_thread};

const GAME_EVENT_BUFFER_SIZE: usize = 128;

#[tokio::main]
async fn main() -> io::Result<()> {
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
