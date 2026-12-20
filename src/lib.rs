#![no_std]

mod memory;
mod settings;

use asr::{
    Process,
    future::next_tick,
    print_message,
    settings::Gui,
    time::Duration,
    timer::{pause_game_time, set_game_time},
};

use crate::{
    memory::GameState,
    settings::{Settings, TimerMode},
};

asr::async_main!(stable);
asr::panic_handler!();

const PROCESS_NAME: &str = "HatinTimeGame.exe";

async fn main() {
    let mut settings = Settings::register();
    asr::print_message("Boop!");

    loop {
        settings.update();

        let process = match Process::attach(PROCESS_NAME) {
            Some(process_found) => {
                print_message("Connected to hatty time");
                process_found
            }
            None => {
                next_tick().await;
                continue;
            }
        };

        process
            .until_closes(async {
                let Some(mut game_state) = GameState::new(&process).await else {
                    print_message("Process closed before signature initialization completed.");
                    return;
                };

                print_message("Finished init! Entering main loop");
                loop {
                    settings.update();
                    game_state.update(&process);

                    pause_game_time();
                    match settings.timer_mode {
                        TimerMode::FullGame => {
                            set_game_time(Duration::seconds_f64(game_state.game_time.current));
                        }
                        TimerMode::IL => {
                            set_game_time(Duration::seconds_f64(game_state.act_time.current));
                        }
                    }

                    next_tick().await;
                }
            })
            .await;
    }
}
