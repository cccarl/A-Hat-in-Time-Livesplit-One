#![no_std]

mod memory;
mod settings;

use asr::{
    Process,
    future::next_tick,
    print_message,
    settings::Gui,
    time::Duration,
    timer::{pause_game_time, set_game_time, set_variable},
};

use crate::{
    memory::GameState,
    settings::{Settings, TimerMode},
};

asr::async_main!(stable);
asr::panic_handler!();

const PROCESS_NAME: &str = "HatinTimeGame.exe";

enum SplitType {
    Instant,
    WaitForIGT,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeRift {
    PurpleMafiaOfCooks,
    PurpleDeadBirdStudio,
    PurpleSleepySubcon,
    PurpleAlpineSkyline,
    PurpleDeepSea,
    PurpleRumbiFactory,
    PurpleTour,
    BlueSewers,
    BlueBazaar,
    BlueOwlExpress,
    BlueMoon,
    BlueVillage,
    BluePipe,
    BlueTwilightBell,
    BlueCurlyTailTrail,
    BlueBalcony,
    BlueLab,
    BlueGallery,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum VolumeKey {
    Birdhouse,
    LavaCake,
    Windmill,
    TwilightBell,
    IllnessBirdhouse,
    IllnessWindmill,
    Slap,
}

async fn main() {
    let mut settings = Settings::register();
    asr::print_message("Boop!");

    loop {
        settings.update();
        if settings.quick_settings_check.changed() {
            settings.load_quick_settings();
        }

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

                let mut should_split = None;
                let mut just_entered_rift = false;
                let mut current_rift: Option<TimeRift> = None;
                let mut last_split_time: f64 = 0.;
                let mut previous_chapter = 0;
                let mut current_volume_split_key: Option<VolumeKey> = None;

                loop {
                    settings.update();
                    if settings.quick_settings_check.changed() {
                        settings.load_quick_settings();
                    }
                    game_state.update(&process);

                    // actions taken when timer unpauses
                    if game_state.game_timer_is_paused.current == 0
                        && game_state.game_timer_is_paused.old == 1
                    {
                        //vars.splitInLoadScreen = false;
                        //vars.posSplitKey = 0f;
                        current_rift = if back_to_hub_check(
                            game_state.chapter.current,
                            game_state.hat_kid_pos.current.x,
                            game_state.hat_kid_pos.current.y,
                            game_state.hat_kid_pos.current.z,
                        ) {
                            None
                        } else {
                            current_rift
                        };
                    }
                    if game_state.timer_state.current == 0 {
                        current_rift = None;
                    }
                    if just_entered_rift {
                        just_entered_rift = false;
                    }
                    if game_state.game_timer_is_paused.changed() && current_rift.is_none() {
                        current_rift = check_current_rift(
                            game_state.chapter.current,
                            game_state.hat_kid_pos.current.x,
                            game_state.hat_kid_pos.current.y,
                            game_state.hat_kid_pos.current.z,
                        );
                        if let Some(rift_name) = current_rift {
                            just_entered_rift = true;
                            set_variable("Rift", time_rift_name(rift_name));
                        } else {
                            set_variable("Rift", "-");
                        }
                    }

                    if game_state.chapter.changed() {
                        previous_chapter = game_state.chapter.old;
                    }

                    if current_volume_split_key.is_none() {
                        current_volume_split_key = trigger_pos_volume_key(
                            game_state.chapter.current,
                            game_state.hat_kid_pos.current.x,
                            game_state.hat_kid_pos.current.y,
                            game_state.hat_kid_pos.current.z,
                        );
                        if current_volume_split_key.is_some() {
                            print_message("New volume key triggered!");
                            print_message(volume_key_to_string(&current_volume_split_key));
                        }
                    }
                    if game_state.game_timer_is_paused.current == 1 {
                        current_volume_split_key = None;
                    }

                    // livesplit controls section (start/split/reset/set igt)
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
                        last_split_time = 0.;
                    }

                    // the time piece count doesn't always count up in sync with the IGT updating
                    // so make sure that the next split happens when the timer updates, and not a frame early
                    if should_split.is_none() {
                        should_split = trigger_split(
                            &game_state,
                            &settings,
                            current_rift,
                            just_entered_rift,
                            last_split_time,
                            previous_chapter,
                            current_volume_split_key,
                        );
                    }

                    let split_and_cleanup = match &should_split {
                        Some(split_type) => match &split_type {
                            SplitType::Instant => true,
                            SplitType::WaitForIGT => match &settings.timer_mode {
                                TimerMode::FullGame => game_state.game_time.increased(),
                                TimerMode::IL => game_state.act_time.increased(),
                            },
                        },
                        None => false,
                    };

                    if split_and_cleanup {
                        asr::timer::split();
                        should_split = None;
                        last_split_time = game_state.game_time.current;
                        current_volume_split_key = None;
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
                game_state.timer_state.current == 1
                    && game_state.timer_state.old == 0
                    && (game_state.time_piece_count.current == 0
                        || game_state.time_piece_count.current == -1)
            } else {
                game_state.timer_state.current == 1 && game_state.timer_state.old == 0
            }
        }
        TimerMode::IL => {
            game_state.act_timer_is_visible.current == 1 && game_state.accum_act_time.current == 0.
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
            && game_state.act_timer_is_visible.old == 1
            && game_state.timer_state.current != 2)
            || (game_state.act_time.decreased() && game_state.act_time.current == 0.);
    }

    false
}

fn trigger_split(
    game_state: &GameState,
    settings: &Settings,
    current_rift: Option<TimeRift>,
    just_entered_rift: bool,
    last_split_time: f64,
    previous_chapter: i32,
    current_volume_split_key: Option<VolumeKey>,
) -> Option<SplitType> {
    if !settings.split {
        return None;
    }

    let igt_was_paused =
        game_state.game_timer_is_paused.current == 1 && game_state.game_timer_is_paused.old == 0;
    let s_since_last_split = game_state.game_time.current - last_split_time;

    // simple splits
    if settings.split_simple_tp
        && (game_state.time_piece_count.current == game_state.time_piece_count.old + 1
            || (game_state.just_got_time_piece.current == 1
                && game_state.just_got_time_piece.old == 0))
        // always split on completing finale
        || (game_state.timer_state.changed() && game_state.timer_state.current == 2)
    {
        return Some(SplitType::WaitForIGT);
    }

    if settings.split_simple_act_entry
        && game_state.act_timer_is_visible.current == 1
        && game_state.act_timer_is_visible.old == 0
        && current_rift.is_none()
        && settings.timer_mode != TimerMode::IL
    {
        return Some(SplitType::Instant);
    }

    if settings.split_simple_dw_bth
        && game_state.chapter.current == 97
        && game_state.chapter.old != 97
        && s_since_last_split > 9.
    {
        return Some(SplitType::Instant);
    }

    if settings.split_simple_std
        && game_state.just_got_time_piece.current == 1
        && game_state.just_got_time_piece.old == 0
        && game_state.chapter.current == 3
        && previous_chapter == 5
    {
        return Some(SplitType::WaitForIGT);
    }

    if settings.splits_simple_yarn && game_state.yarn.current == game_state.yarn.old + 1 {
        return Some(SplitType::Instant);
    }

    if settings.splits_simple_cp
        && game_state.checkpoint.increased()
        && game_state.checkpoint.current != 0
    {
        return Some(SplitType::Instant);
    }

    // act and rift entry splits
    if check_entry_split(
        game_state,
        settings,
        current_rift,
        just_entered_rift,
        s_since_last_split,
    ) {
        return Some(SplitType::Instant);
    }

    // detailed splits
    match current_rift {
        Some(rift) => {
            // time piece
            if (game_state.time_piece_count.current == game_state.time_piece_count.old + 1
                && settings.check_rift_time_piece_setting(&rift)
                || game_state.just_got_time_piece.current == 1)
                && game_state.just_got_time_piece.old == 0
            {
                return Some(SplitType::WaitForIGT);
            }

            // checkpoint
            if game_state.checkpoint.increased()
                && game_state.checkpoint.current != 0
                && settings.check_rift_checkpoint_setting(&rift)
            {
                return Some(SplitType::Instant);
            }
        }
        None => {
            // time piece
            if game_state.time_piece_count.changed() || game_state.just_got_time_piece.changed() {
                let chapter_act_tp_setting =
                    settings.build_tp_key(game_state.chapter.current, game_state.act.current);
                let chapter_act_tp_cp_setting = settings.build_tp_key_cp(
                    game_state.chapter.current,
                    game_state.act.current,
                    game_state.checkpoint.current,
                );
                if ((game_state.time_piece_count.current == game_state.time_piece_count.old + 1)
                    || (game_state.time_piece_count.current == 1
                        && game_state.time_piece_count.old == 0))
                    && (settings.setting_enabled(&chapter_act_tp_setting)
                        || settings.setting_enabled(&chapter_act_tp_cp_setting))
                {
                    return Some(SplitType::Instant);
                }
            }

            // checkpoint
            if game_state.checkpoint.changed() {
                let chapter_act_cp_setting = settings.build_cp_key(
                    game_state.chapter.current,
                    game_state.act.current,
                    game_state.checkpoint.current,
                );
                if settings.setting_enabled(&chapter_act_cp_setting) {
                    return Some(SplitType::Instant);
                }
            }

            // position split
            if let Some(volume_key) = current_volume_split_key {
                let setting_vol_key =
                    settings.build_pos_key(game_state.chapter.current, game_state.act.current);
                if settings.setting_enabled(&setting_vol_key)
                    && trigger_split_at_pos(
                        volume_key,
                        game_state.hat_kid_pos.current.x,
                        game_state.hat_kid_pos.current.y,
                        game_state.hat_kid_pos.current.z,
                    )
                {
                    print_message("Position split triggered.");
                    return Some(SplitType::Instant);
                }
            }

            // position splits when timer is paused / unpaused
            if igt_was_paused
                && should_split_at_this_pos_pause(
                    settings,
                    game_state.chapter.current,
                    game_state.hat_kid_pos.current.x,
                    game_state.hat_kid_pos.current.y,
                    game_state.hat_kid_pos.current.z,
                )
            {
                return Some(SplitType::Instant);
            }

            // paused with certain checkpoint (hardcoded to heating up mafia town death warp in lighthouse route)
            if igt_was_paused
                && game_state.checkpoint.current == 59
                && game_state.act.current == 6
                && game_state.chapter.current == 1
                && settings.splits_detailed_cp_1_6_59_pause
            {
                return Some(SplitType::Instant);
            }
        }
    }

    None
}

fn check_entry_split(
    game_state: &GameState,
    settings: &Settings,
    current_rift: Option<TimeRift>,
    just_entered_rift: bool,
    seconds_since_last_split: f64,
) -> bool {
    if settings.timer_mode != TimerMode::FullGame {
        return false;
    }

    if let Some(rift) = current_rift {
        return just_entered_rift
            && settings.check_rift_entry_setting(&rift)
            && seconds_since_last_split > 2.;
    }

    if game_state.act_timer_is_visible.current != 1 || game_state.act_timer_is_visible.old != 0 {
        return false;
    }

    let chapter_act_entry_key =
        settings.build_act_entry_key(game_state.chapter.current, game_state.act.current);
    let chapter_only_act_entry_key = settings
        .build_act_entry_key_with_chapter_only(game_state.chapter.current, game_state.act.current);

    settings.setting_enabled(&chapter_act_entry_key)
        || settings.setting_enabled(&chapter_only_act_entry_key)
}

fn time_rift_name(rift: TimeRift) -> &'static str {
    match rift {
        TimeRift::PurpleMafiaOfCooks => "Purple - Mafia of Cooks",
        TimeRift::PurpleDeadBirdStudio => "Purple - Dead Bird Studio",
        TimeRift::PurpleSleepySubcon => "Purple - Sleepy Subcon",
        TimeRift::PurpleAlpineSkyline => "Purple - Alpine Skyline",
        TimeRift::PurpleDeepSea => "Purple - Deep Sea",
        TimeRift::PurpleRumbiFactory => "Purple - Rumbi Factory",
        TimeRift::PurpleTour => "Purple - Tour",
        TimeRift::BlueSewers => "Blue - Sewers",
        TimeRift::BlueBazaar => "Blue - Bazaar",
        TimeRift::BlueOwlExpress => "Blue - Owl Express",
        TimeRift::BlueMoon => "Blue - Moon",
        TimeRift::BlueVillage => "Blue - Village",
        TimeRift::BluePipe => "Blue - Pipe",
        TimeRift::BlueTwilightBell => "Blue - Twilight Bell",
        TimeRift::BlueCurlyTailTrail => "Blue - Curly Tail Trail",
        TimeRift::BlueBalcony => "Blue - Balcony",
        TimeRift::BlueLab => "Blue - Lab",
        TimeRift::BlueGallery => "Blue - Gallery",
    }
}

fn volume_key_to_string(key: &Option<VolumeKey>) -> &'static str {
    match key {
        Some(VolumeKey::Birdhouse) => "Birdhouse",
        Some(VolumeKey::LavaCake) => "Lava Cake",
        Some(VolumeKey::Windmill) => "Windmill",
        Some(VolumeKey::TwilightBell) => "Twilight Bell",
        Some(VolumeKey::IllnessBirdhouse) => "Illness Birdhouse",
        Some(VolumeKey::IllnessWindmill) => "Illness Windmill",
        Some(VolumeKey::Slap) => "Slap",
        None => "None",
    }
}

/// Returns the current rift based on Hat Kid's position. It uses either the
/// rift orb or Hat Kid's position at the start of the rift.
fn check_current_rift(chapter: i32, x: f32, y: f32, z: f32) -> Option<TimeRift> {
    // purple rifts
    if chapter == 1
        && ((x > 4070. && x < 4250. && y > -5550. && y < -5350. && z > -900. && z < -700.)
            || (x > 13200. && x < 13250. && y > -120. && y < -80. && z > -250.))
    {
        return Some(TimeRift::PurpleMafiaOfCooks);
    } else if chapter == 2
        && ((x > 8350. && x < 8500. && y > -2250. && y < -2100. && z > 2700. && z < 2870.)
            || (x > 7750. && x < 7800. && y > -10500. && y < -10400. && z > 1000.))
    {
        return Some(TimeRift::PurpleDeadBirdStudio);
    } else if chapter == 3
        && ((x > 13100. && x < 13300. && y > 25150. && y < 25350. && z > 2300. && z < 2500.)
            || (x > 6100. && x < 6150. && y > 32400. && y < 32500. && z > 550.))
    {
        return Some(TimeRift::PurpleSleepySubcon);
    } else if chapter == 4
        && ((x > 16700. && x < 16850. && y > 28750. && y < 28900. && z > -5100. && z < -4800.)
            || (x > -11700. && x < -11600. && y > -11700. && y < -11600. && z > -4000.))
    {
        return Some(TimeRift::PurpleAlpineSkyline);
    } else if chapter == 6
        && ((x > 1860. && x < 3000. && y > 6400. && y < 6550. && z > 4000. && z < 4200.)
            || (x > -15700. && x < -15600. && y > 870. && y < 910. && z > 3200.))
    {
        return Some(TimeRift::PurpleDeepSea);
    } else if chapter == 7
        && ((x > 750. && x < 900. && y > 1200. && y < 1350. && z > 1250. && z < 1450.)
            || (x > -400. && x < -300. && y > -8400. && y < -8300. && z > 1000.))
    {
        return Some(TimeRift::PurpleRumbiFactory);
    } else if (x > -4220. && x < -4120. && y > -800. && y < -710. && z > 1300. && z < 1500.)
        || (x > 13100. && x < 13200. && y > -250. && y < -200. && z > 2650.)
    {
        return Some(TimeRift::PurpleTour);
    }
    // blue rifts
    else if chapter == 1
        && ((x > -200. && x < -150. && y > -410. && y < -360. && z > 60. && z < 120.)
            || (x > 640. && x < 850. && y > 4000. && y < 4140. && z > 760. && z < 960.))
    {
        return Some(TimeRift::BlueSewers);
    } else if chapter == 1
        && ((x > -200. && x < -150. && y > -150. && y < -120. && z > 60. && z < 120.)
            || (x > -3150. && x < -3030. && y > -2480. && y < -2360. && z > 400. && z < 600.))
    {
        return Some(TimeRift::BlueBazaar);
    } else if chapter == 2
        && ((x > -2710. && x < -2500. && y > 1020. && y < 1230. && z > 10. && z < 100.)
            || (x > -53920. && x < -53810. && y > -9260. && y < -9150. && z > 100. && z < 290.))
    {
        return Some(TimeRift::BlueOwlExpress);
    } else if chapter == 2
        && ((x > 2600. && x < 2850. && y > 850. && y < 1100. && z > 0. && z < 100.)
            || (x > -3950. && x < -3830. && y > -100. && y < 0. && z > 390. && z < 570.))
    {
        return Some(TimeRift::BlueMoon);
    } else if chapter == 3
        && ((x > -2800. && x < -2400. && y > -1800. && y < -1450. && z > 60. && z < 120.)
            || (x > 1190. && x < 1290. && y > 26250. && y < 26350. && z > 3450. && z < 3630.))
    {
        return Some(TimeRift::BlueVillage);
    } else if chapter == 3
        && ((x > 1780. && x < 2000. && y > -11384. && y < -9350. && z > 60. && z < 120.)
            || (x > -130. && x < -20. && y > 7250. && y < 7360. && z > 500. && z < 640.))
    {
        return Some(TimeRift::BluePipe);
    } else if chapter == 4
        && ((x > 7600. && x < 7900. && y > 1100. && y < 1400. && z > -500. && z < -100.)
            || (x > 6330. && x < 6450. && y > 72060. && y < 72180. && z > 5150. && z < 5300.))
    {
        return Some(TimeRift::BlueTwilightBell);
    } else if chapter == 4
        && ((x > 5700. && x < 6000. && y > 3100. && y < 3400. && z > -500. && z < -100.)
            || (x > 56380. && x < 56500. && y > 6740. && y < 6840. && z > -1690. && z < -1500.))
    {
        return Some(TimeRift::BlueCurlyTailTrail);
    } else if chapter == 6
        && ((x > 3700. && x < 3950. && y > 4300. && y < 4550. && z > 1200. && z < 1400.)
            || (x > -950. && x < -840. && y > -1410. && y < -1310. && z > 7690. && z < 7850.))
    {
        return Some(TimeRift::BlueBalcony);
    } else if (x > -1180. && x < -920. && y > 4050. && y < 4350. && z > 200. && z < 300.)
        || (x > -3940. && x < -3840. && y > -80. && y < 20. && z > -520. && z < -350.)
    {
        return Some(TimeRift::BlueLab);
    } else if (x > 7250. && x < 7550. && y > 100. && y < 400. && z > -500. && z < -400.)
        || (x > 3100. && x < 3220. && y > -2400. && y < -2270. && z > 130. && z < 310.)
    {
        return Some(TimeRift::BlueGallery);
    }

    None
}

/// Checks if Hat Kid was moved to the hub.
fn back_to_hub_check(chapter: i32, x: f32, y: f32, z: f32) -> bool {
    if x > -690. && x < -660. && y > 1525. && y < 1555. && z > 225. && z < 260. {
        return true;
    }

    if chapter == 1 && x > 195. && x < 425. && y > 0. && y < 200. {
        return true;
    }

    if chapter == 2 && x > 2345. && x < 2555. && y > 110. && y < 320. && z > 0. && z < 200. {
        return true;
    }

    // Older patches.
    if chapter == 2 && x > 2300. && x < 2550. && y > -160. && y < 60. && z > 0. && z < 200. {
        return true;
    }

    if chapter == 3 && x > -2120. && x < -1910. && y > -2010. && y < -1800. && z > 0. && z < 150. {
        return true;
    }

    if chapter == 4 && x > -690. && x < -480. && y > -4065. && y < -3855. && z > -325. && z < -240.
    {
        return true;
    }

    if chapter == 5 && x > -1365. && x < -1155. && y > -125. && y < 85. && z > 280. && z < 350. {
        return true;
    }

    if chapter == 6
        && x > 19365.
        && x < 21375.
        && y > -24840.
        && y < -22830.
        && z > 1200.
        && z < 1400.
    {
        return true;
    }

    if chapter == 7
        && x > 25260.
        && x < 27270.
        && y > -24015.
        && y < -22005.
        && z > 1190.
        && z < 1500.
    {
        return true;
    }

    // Death Wish.
    if chapter == 97 && x > -2410. && x < -2200. && y > -2185. && y < -1975. && z > -65. && z < 200.
    {
        return true;
    }

    // Mod levels.
    if chapter == 99 && x > 1500. && x < 1710. && y > 1525. && y < 1735. && z > 400. && z < 500. {
        return true;
    }

    false
}

/// Checks whether Hat Kid touched a position volume that unlocks a later
/// position split. The caller should remember which key was touched.
fn trigger_pos_volume_key(chapter: i32, x: f32, y: f32, z: f32) -> Option<VolumeKey> {
    if chapter == 4
        && x > -11000.
        && x < -9000.
        && y > 32000.
        && y < 34000.
        && z > -1000.
        && z < 500.
    {
        return Some(VolumeKey::Birdhouse);
    }

    if chapter == 4
        && x > 36500.
        && x < 38000.
        && y > -13000.
        && y < -11000.
        && z > 4500.
        && z < 5500.
    {
        return Some(VolumeKey::LavaCake);
    }

    if chapter == 4
        && x > 47000.
        && x < 49000.
        && y > 21000.
        && y < 22000.
        && z > 1000.
        && z < 2500.
    {
        return Some(VolumeKey::Windmill);
    }

    if chapter == 4 && x > 7000. && x < 8500. && y > 43000. && y < 45000. && z > -1000. && z < 1000.
    {
        return Some(VolumeKey::TwilightBell);
    }

    if chapter == 4
        && x > -15300.
        && x < -14400.
        && y > 47750.
        && y < 49000.
        && z > -1650.
        && z < -1300.
    {
        return Some(VolumeKey::IllnessBirdhouse);
    }

    if chapter == 4
        && x > 41000.
        && x < 42500.
        && y > 29000.
        && y < 30500.
        && z > 2400.
        && z < 2800.
    {
        return Some(VolumeKey::IllnessWindmill);
    }

    if chapter == 5 && x > -30000. && x < -28000. {
        return Some(VolumeKey::Slap);
    }

    None
}

/// Checks whether Hat Kid is inside an actual position split volume.
fn trigger_split_at_pos(volume_key: VolumeKey, x: f32, y: f32, z: f32) -> bool {
    match volume_key {
        VolumeKey::Birdhouse => {
            if x > -24000. && x < -23000. && y > 29000. && y < 30500. && z > 4000. && z < 6000. {
                return true;
            }
        }
        VolumeKey::LavaCake => {
            if x > 3000. && x < 30400. && y > -28500. && y < -27353. && z > 3200. && z < 4000. {
                return true;
            }
        }
        VolumeKey::Windmill => {
            if x > 71600. && x < 72300. && y > 21500. && y < 22700. && z > 1500. && z < 2100. {
                return true;
            }
        }
        VolumeKey::TwilightBell => {
            if x > 4600. && x < 8700. && y > 69000. && y < 70000. && z > 4000. && z < 5400. {
                return true;
            }
        }
        VolumeKey::IllnessBirdhouse => {
            if z < -9680. {
                return true;
            }
        }
        VolumeKey::IllnessWindmill => {
            if z < -4230. {
                return true;
            }
        }
        VolumeKey::Slap => {
            if x > -38300. && x < -38190. {
                return true;
            }
        }
    }

    false
}

/// Checks if Hat Kid is at a position that triggers a pause-based split.
/// This function returns true when the timer pauses and Hat Kid is in a specific location:
/// - Chapter 1-4: Enter Mafia HQ after pausing
/// - Chapter 2-6: Basement boss entry (Death Wish Any%)
/// - Chapter 3-2: Inside Well
/// - Chapter 3-4: QVM inside Manor
/// - Chapter 4-99: Alpine intro (after zipline screen fades)
pub fn should_split_at_this_pos_pause(
    settings: &Settings,
    chapter: i32,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    // Chapter 1 - Enter Mafia HQ (1-4)
    if chapter == 1
        && settings.splits_detailed_cp_1_4_0_pause_pos
        && x > 3500.
        && x < 4500.
        && y > -3500.
        && y < -3000.
        && z > 8000.
        && z < 9000.
    {
        return true;
    }

    // Chapter 2 - Basement boss entry (2-6)
    if chapter == 2
        && settings.splits_detailed_cp_2_6_0_pause_pos
        && x > 5500.
        && x < 9500.
        && y > 5000.
        && y < 12000.
        && z < 4000.
    {
        return true;
    }

    // Chapter 3 - Inside Well (3-2)
    if chapter == 3
        && settings.splits_detailed_cp_3_2_0_pause_pos
        && x > 15800.
        && x < 17000.
        && y > 10900.
        && y < 11900.
        && z < 2000.
    {
        return true;
    }

    // Chapter 3 - QVM inside Manor (3-4)
    if chapter == 3
        && settings.splits_detailed_cp_3_4_0_pause_pos
        && x > -28000.
        && x < -26000.
        && y > 2000.
        && y < 3400.
        && z > 200.
        && z < 1200.
    {
        return true;
    }

    // Chapter 4 - Alpine intro (4-99)
    if chapter == 4
        && settings.splits_detailed_cp_4_99_0_pause_pos
        && x > 37000.
        && x < 41000.
        && y > 47000.
        && y < 51000.
        && z > -14000.
        && z < -5000.
    {
        return true;
    }

    false
}
