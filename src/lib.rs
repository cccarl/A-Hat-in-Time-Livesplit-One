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

        let mut should_split = false;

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

                    if start(&game_state, &settings) {
                        asr::timer::start();
                    }

                    if reset(&game_state, &settings) {
                        asr::timer::reset();
                    }

                    // the time piece count doesn't always count up in sync with the IGT updating
                    // so make sure that the next split happens when the timer updates, and not a frame early
                    if !should_split {
                        should_split = trigger_split(&game_state, &settings);
                    }

                    match settings.timer_mode {
                        TimerMode::FullGame => {
                            if game_state.game_time.increased() && should_split {
                                asr::timer::split();
                                should_split = false;
                            }
                        }
                        TimerMode::IL => {
                            if game_state.act_time.increased() && should_split {
                                asr::timer::split();
                                should_split = false;
                            }
                        }
                    }

                    next_tick().await;
                }
            })
            .await;
    }
}

fn start(game_state: &GameState, settings: &Settings) -> bool {
    if !settings.start {
        return false;
    }

    match settings.timer_mode {
        TimerMode::FullGame => {
            if settings.start_new_file {
                return game_state.timer_state.current == 1
                    && game_state.timer_state.old == 0
                    && (game_state.time_piece_count.current == 0
                        || game_state.time_piece_count.current == -1);
            } else {
                return game_state.timer_state.current == 1 && game_state.timer_state.old == 0;
            }
        }
        TimerMode::IL => {
            return game_state.act_timer_is_visible.current == 1
                && game_state.accum_act_time.current == 0.;
        }
    }
}

fn reset(game_state: &GameState, settings: &Settings) -> bool {
    if !settings.reset {
        return false;
    }

    if game_state.timer_state.current == 0 && game_state.timer_state.old == 1 {
        return true;
    }

    if settings.timer_mode == TimerMode::IL {
        return (game_state.act_timer_is_visible.current == 0
            && game_state.act_timer_is_visible.old == 1)
            || (game_state.act_time.decreased() && game_state.act_time.current == 0.);
    }

    false
}

fn trigger_split(game_state: &GameState, settings: &Settings) -> bool {
    if settings.split_simple_tp {
        if game_state.time_piece_count.current == game_state.time_piece_count.old + 1
            || (game_state.just_got_time_piece.current == 1
                && game_state.just_got_time_piece.old == 0)
        {
            return true;
        }
    }

    //vars.actTimerIsVisible.Current == 1 && vars.actTimerIsVisible.Old == 0 && vars.currentRift == "none" && settings["splits_actEntry"] && !settings["settings_ILMode"]
    // TODO act entry, needs current rift so it's WIP, that only got achieved with hat kid's position
    // if settings.split_simple_act_entry
    //     && game_state.act_timer_is_visible.current == 1
    //     && game_state.act_timer_is_visible.old == 0
    //     && settings.timer_mode != TimerMode::IL
    // {
    //     return true;
    // }

    // TODO missing: ellapsed timer since split > 9 to avoid double splits when a TP split triggers,
    if settings.split_simple_dw_bth
        && game_state.chapter.current == 97
        && game_state.chapter.old != 97
    {
        return true;
    }
    // TODO save last chapter that was entered, that way the condition "vars.lastChapter == 5" can be added for better consistency
    if settings.split_simple_std
        && game_state.just_got_time_piece.current == 1
        && game_state.just_got_time_piece.old == 0
        && game_state.chapter.current == 3
    {
        return true;
    }

    if settings.splits_simple_yarn && game_state.yarn.current == game_state.yarn.old + 1 {
        return true;
    }

    if settings.splits_simple_cp
        && game_state.checkpoint.increased()
        && game_state.checkpoint.current != 0
    {
        return true;
    }

    false
}
