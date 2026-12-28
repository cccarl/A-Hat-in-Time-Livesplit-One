use asr::{
    settings::{Gui, Map, gui::Title},
    string::ArrayString,
    watcher::Pair,
};

use crate::TimeRift;
use core::fmt::Write;

const STRING_SIZE: usize = 64;

#[derive(Gui, Copy, Clone, Default, PartialEq, core::cmp::Eq)]
pub enum TimerMode {
    /// Full Game
    #[default]
    FullGame,

    /// Individual Level
    IL,
}

#[derive(Gui, Copy, Clone, Default, PartialEq, core::cmp::Eq)]
pub enum SettingQuickOptions {
    #[default]
    /// Pick An Option
    Waiting,

    /// Check Time Pieces
    CheckTimePieces,

    /// Check Act Entries
    CheckActEntries,

    /// Check Rift Entries
    CheckRiftEntries,

    /// Uncheck Time Pieces
    UncheckTimePieces,

    /// Uncheck Act Entries
    UncheckActEntries,

    /// Check Rift Entries
    UncheckRiftEntries,
}

#[derive(Gui)]
pub struct Settings {
    /// Timer Mode
    pub timer_mode: TimerMode,

    #[heading_level = 0]
    /// Main Options
    _opt: Title,

    #[default = true]
    /// Enable Start
    pub start: bool,
    #[default = true]
    /// Start Only on Empty Files
    pub start_new_file: bool,
    #[default = true]
    /// Enable Reset
    pub reset: bool,
    #[default = true]
    /// Enable Split
    pub split: bool,

    #[heading_level = 0]
    /// Simple Splits
    _split_simple: Title,

    #[default = true]
    /// Time Pieces
    pub split_simple_tp: bool,
    #[default = false]
    /// Act Entry
    pub split_simple_act_entry: bool,
    #[default = true]
    /// Death Wish Back To Hub
    pub split_simple_dw_bth: bool,
    #[default = true]
    /// Death Wish Seal The Deal
    pub split_simple_std: bool,
    #[default = false]
    /// Checkpoint
    pub splits_simple_cp: bool,
    #[default = false]
    /// Yarn
    pub splits_simple_yarn: bool,

    #[heading_level = 0]
    /// Detailed Splits
    ///
    /// Enable individual act, checkpoint, position, and time-piece splits.
    _split_detailed: Title,

    /// Shortcuts
    pub quick_settings_check: Pair<SettingQuickOptions>,

    #[heading_level = 1]
    /// Mafia Town
    _split_detailed_chapter_1: Title,

    #[heading_level = 2]
    /// Welcome to Mafia Town
    _split_detailed_act_1_1: Title,

    #[default = false]
    /// Act Entry
    ///
    /// Also triggers when entering a time rift from this chapter using the telescope.
    pub splits_detailed_entry_1_1: bool,
    #[default = false]
    /// Umbrella Fight
    pub splits_detailed_cp_1_1_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_1: bool,

    #[heading_level = 2]
    /// Barrel Battle
    _split_detailed_act_1_2: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_2: bool,
    #[default = false]
    /// Battle Start
    pub splits_detailed_cp_1_2_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_2: bool,

    #[heading_level = 2]
    /// She Came From Outer Space
    _split_detailed_act_1_3: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_3: bool,
    #[default = false]
    /// Scare
    pub splits_detailed_cp_1_3_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_3: bool,

    #[heading_level = 2]
    /// Down With The Mafia!
    _split_detailed_act_1_4: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_4: bool,
    #[default = false]
    /// Enter HQ
    ///
    /// Triggers when entering Mafia HQ after the timer pauses.
    pub splits_detailed_cp_1_4_0_pause_pos: bool,
    #[default = false]
    /// Vent
    pub splits_detailed_cp_1_4_1: bool,
    #[default = false]
    /// Boss
    pub splits_detailed_cp_1_4_2: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_4: bool,

    #[heading_level = 2]
    /// Cheating The Race
    _split_detailed_act_1_5: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_5: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_5: bool,

    #[heading_level = 2]
    /// Heating Up Mafia Town
    _split_detailed_act_1_6: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_6: bool,
    #[default = false]
    /// Death
    ///
    /// Only recommended for routes that do the beach faucet after the death as the last one.
    pub splits_detailed_cp_1_6_59_pause: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_6: bool,

    #[heading_level = 2]
    /// The Golden Vault
    _split_detailed_act_1_7: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_7: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_7: bool,

    #[heading_level = 1]
    /// Battle of the Birds
    _split_detailed_chapter_2: Title,

    #[heading_level = 2]
    /// Dead Bird Studio
    _split_detailed_act_2_1: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_1: bool,
    #[default = false]
    /// Warp Exploit
    ///
    /// Only recommended for routes that use the warp exploit.
    pub splits_detailed_cp_2_1_5: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_1: bool,

    #[heading_level = 2]
    /// Murder on the Owl Express
    _split_detailed_act_2_2: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_2: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_2: bool,

    #[heading_level = 2]
    /// Picture Perfect
    _split_detailed_act_2_3: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_3: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_3: bool,

    #[heading_level = 2]
    /// Train Rush
    _split_detailed_act_2_4: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_4: bool,
    #[default = false]
    /// Intro
    pub splits_detailed_cp_2_4_1: bool,
    #[default = false]
    /// Exit to Roof
    pub splits_detailed_cp_2_4_4: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_4: bool,

    #[heading_level = 2]
    /// The Big Parade
    _split_detailed_act_2_5: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_5: bool,
    #[default = false]
    /// Intro
    pub splits_detailed_cp_2_5_1: bool,
    #[default = false]
    /// Waiting Time #1
    pub splits_detailed_cp_2_5_2: bool,
    #[default = false]
    /// Waiting Time #2
    pub splits_detailed_cp_2_5_3: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_5: bool,

    #[heading_level = 2]
    /// Award Ceremony
    _split_detailed_act_2_6: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_6: bool,
    #[default = false]
    /// Elevator to Boss
    ///
    /// This is for the fake and real finale time pieces and entries.
    pub splits_detailed_cp_2_6_0_pause_pos: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_6: bool,

    #[heading_level = 1]
    /// Subcon Forest
    _split_detailed_chapter_3: Title,

    #[heading_level = 2]
    /// Contractual Obligations
    _split_detailed_act_3_1: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_1: bool,

    #[heading_level = 2]
    /// The Subcon Well
    _split_detailed_act_3_2: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_2: bool,
    #[default = false]
    /// Inside Well
    pub splits_detailed_cp_3_2_0_pause_pos: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_2: bool,

    #[heading_level = 2]
    /// Toilet of Doom
    _split_detailed_act_3_3: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_3: bool,
    #[default = false]
    /// Fight Start
    pub splits_detailed_cp_3_3_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_3: bool,

    #[heading_level = 2]
    /// Queen Vanessa's Manor
    _split_detailed_act_3_4: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_4: bool,
    #[default = false]
    /// Inside Manor
    pub splits_detailed_cp_3_4_0_pause_pos: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_4: bool,

    #[heading_level = 2]
    /// Mail Delivery Service
    _split_detailed_act_3_5: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_5: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_5: bool,

    #[heading_level = 2]
    /// Your Contract Has Expired
    _split_detailed_act_3_6: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_6: bool,
    #[default = false]
    /// Fight Start
    pub splits_detailed_cp_3_6_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_6: bool,

    #[heading_level = 1]
    /// Alpine Skyline
    _split_detailed_chapter_4: Title,
    #[heading_level = 2]
    /// Alpine Skyline Routes
    _split_detailed_act_4_99: Title,

    #[default = false]
    /// Intro Entry
    pub splits_detailed_entry_4_99: bool,
    #[default = false]
    /// Intro End
    ///
    /// Triggers when returning to the hub after the screen fades to white in the zipline.
    pub splits_detailed_cp_4_99_0_pause_pos: bool,
    #[default = false]
    /// Birdhouse Arrival
    ///
    /// Triggers close to the end of the zipline.
    pub splits_detailed_pos_4_40: bool,
    #[default = false]
    /// Lava Cake Arrival
    ///
    /// Triggers close to the end of the zipline.
    pub splits_detailed_pos_4_41: bool,
    #[default = false]
    /// Windmill Arrival
    ///
    /// Triggers close to the end of the zipline.
    pub splits_detailed_pos_4_42: bool,
    #[default = false]
    /// Twilight Bell Arrival
    ///
    /// Triggers close to the end of the zipline.
    pub splits_detailed_pos_4_43: bool,
    #[default = false]
    /// The Illness Has Spread - Birdhouse Warp
    pub splits_detailed_pos_4_44: bool,
    #[default = false]
    /// The Illness Has Spread - Windmill Warp
    pub splits_detailed_pos_4_45: bool,
    #[default = true]
    /// Time Pieces
    pub splits_detailed_tp_4: bool,

    #[heading_level = 1]
    /// Time's End - The Finale
    _split_detailed_chapter_5: Title,
    #[heading_level = 2]
    /// Finale
    _split_detailed_act_5_1: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_5_1: bool,
    #[default = false]
    /// Enter Castle
    ///
    /// Only recommended for individual-level runs.
    pub splits_detailed_cp_5_1_1: bool,
    #[default = false]
    /// Big Doors 1
    pub splits_detailed_cp_5_1_2: bool,
    #[default = false]
    /// Big Doors 2
    pub splits_detailed_cp_5_1_3: bool,
    #[default = false]
    /// Slap
    pub splits_detailed_pos_5_1: bool,
    #[default = false]
    /// Hyper Zone
    pub splits_detailed_cp_5_1_10: bool,
    #[default = true]
    /// Time Pieces
    pub splits_detailed_tp_5: bool,

    #[heading_level = 1]
    /// The Arctic Cruise
    _split_detailed_chapter_6: Title,

    #[heading_level = 2]
    /// Bon Voyage!
    _split_detailed_act_6_1: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_6_1: bool,
    #[default = false]
    /// Check-in
    pub splits_detailed_cp_6_1_3: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_6_1: bool,

    #[heading_level = 2]
    /// Ship Shape
    _split_detailed_act_6_2: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_6_2: bool,
    #[default = false]
    /// Job Start
    pub splits_detailed_cp_6_2_1: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_6_2: bool,

    #[heading_level = 2]
    /// Rock The Boat
    _split_detailed_act_6_3: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_6_3: bool,
    #[default = false]
    /// Sink the Boat
    pub splits_detailed_cp_6_3_1: bool,
    #[default = false]
    /// First Group Saved
    pub splits_detailed_cp_6_3_2: bool,
    #[default = false]
    /// Second Group Saved
    pub splits_detailed_cp_6_3_3: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_6_3: bool,

    #[heading_level = 1]
    /// Nyakuza Metro
    _split_detailed_act_7_1: Title,

    #[default = false]
    /// Any Act Entry
    pub splits_detailed_entry_7_1: bool,
    #[default = true]
    /// Time Pieces
    pub splits_detailed_tp_7: bool,

    #[heading_level = 1]
    /// Time Rifts - Blue
    _split_detailed_rift_blue: Title,

    #[heading_level = 2]
    /// Sewers
    _split_detailed_rift_blue_sewers: Title,

    #[default = false]
    /// Entry
    pub tr_blue_sewers_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_sewers_cp: bool,

    #[default = false]
    /// Time Piece
    pub tr_blue_sewers_tp: bool,

    #[heading_level = 2]
    /// Bazaar
    _split_detailed_rift_blue_bazaar: Title,
    #[default = false]
    /// Entry
    pub tr_blue_bazaar_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_bazaar_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_bazaar_tp: bool,

    #[heading_level = 2]
    /// The Owl Express
    _split_detailed_rift_blue_owl_express: Title,
    #[default = false]
    /// Entry
    pub tr_blue_owl_express_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_owl_express_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_owl_express_tp: bool,

    #[heading_level = 2]
    /// The Moon
    _split_detailed_rift_blue_moon: Title,
    #[default = false]
    /// Entry
    pub tr_blue_moon_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_moon_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_moon_tp: bool,

    #[heading_level = 2]
    /// Village
    _split_detailed_rift_blue_village: Title,
    #[default = false]
    /// Entry
    pub tr_blue_village_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_village_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_village_tp: bool,

    #[heading_level = 2]
    /// Pipe
    _split_detailed_rift_blue_pipe: Title,
    #[default = false]
    /// Entry
    pub tr_blue_pipe_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_pipe_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_pipe_tp: bool,

    #[heading_level = 2]
    /// Twilight Bell
    _split_detailed_rift_blue_twilight_bell: Title,
    #[default = false]
    /// Entry
    pub tr_blue_twilight_bell_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_twilight_bell_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_twilight_bell_tp: bool,

    #[heading_level = 2]
    /// Curly Tail Trail
    _split_detailed_rift_blue_curly_tail_trail: Title,
    #[default = false]
    /// Entry
    pub tr_blue_curly_tail_trail_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_curly_tail_trail_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_curly_tail_trail_tp: bool,

    #[heading_level = 2]
    /// Balcony
    _split_detailed_rift_blue_balcony: Title,
    #[default = false]
    /// Entry
    pub tr_blue_balcony_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_balcony_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_balcony_tp: bool,

    #[heading_level = 2]
    /// The Lab
    _split_detailed_rift_blue_lab: Title,
    #[default = false]
    /// Entry
    pub tr_blue_lab_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_lab_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_lab_tp: bool,

    #[heading_level = 2]
    /// The Gallery
    _split_detailed_rift_blue_gallery: Title,
    #[default = false]
    /// Entry
    pub tr_blue_gallery_entry: bool,

    #[default = false]
    /// Room Completed
    pub tr_blue_gallery_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_blue_gallery_tp: bool,

    #[heading_level = 1]
    /// Time Rifts - Purple
    _split_detailed_rift_purple: Title,

    #[heading_level = 2]
    /// Mafia of Cooks
    _split_detailed_rift_purple_mafia_of_cooks: Title,
    #[default = false]
    /// Entry
    pub tr_purple_mafia_of_cooks_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_mafia_of_cooks_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_mafia_of_cooks_tp: bool,

    #[heading_level = 2]
    /// Dead Bird Studio
    _split_detailed_rift_purple_dead_bird_studio: Title,
    #[default = false]
    /// Entry
    pub tr_purple_dead_bird_studio_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_dead_bird_studio_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_dead_bird_studio_tp: bool,

    #[heading_level = 2]
    /// Sleepy Subcon
    _split_detailed_rift_purple_sleepy_subcon: Title,
    #[default = false]
    /// Entry
    pub tr_purple_sleepy_subcon_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_sleepy_subcon_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_sleepy_subcon_tp: bool,

    #[heading_level = 2]
    /// Alpine Skyline
    _split_detailed_rift_purple_alpine_skyline: Title,
    #[default = false]
    /// Entry
    pub tr_purple_alpine_skyline_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_alpine_skyline_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_alpine_skyline_tp: bool,

    #[heading_level = 2]
    /// Deep Sea
    _split_detailed_rift_purple_deep_sea: Title,
    #[default = false]
    /// Entry
    pub tr_purple_deep_sea_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_deep_sea_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_deep_sea_tp: bool,

    #[heading_level = 2]
    /// Rumbi Factory
    _split_detailed_rift_purple_rumbi_factory: Title,
    #[default = false]
    /// Entry
    pub tr_purple_rumbi_factory_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_rumbi_factory_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_rumbi_factory_tp: bool,

    #[heading_level = 2]
    /// Tour
    _split_detailed_rift_purple_tour: Title,
    #[default = false]
    /// Entry
    pub tr_purple_tour_entry: bool,
    #[default = false]
    /// Room Completed
    pub tr_purple_tour_cp: bool,
    #[default = true]
    /// Time Piece
    pub tr_purple_tour_tp: bool,
}

impl Settings {
    pub fn build_tp_key(&self, chapter: i32, act: i32) -> ArrayString<STRING_SIZE> {
        let mut key = ArrayString::new();
        let _ = write!(&mut key, "splits_detailed_tp_{chapter}_{act}");
        key
    }
    pub fn build_tp_key_cp(&self, chapter: i32, act: i32, cp: i32) -> ArrayString<STRING_SIZE> {
        let mut key = ArrayString::new();
        let _ = write!(&mut key, "splits_detailed_tp_{chapter}_{act}_{cp}");
        key
    }
    pub fn build_cp_key(&self, chapter: i32, act: i32, cp: i32) -> ArrayString<STRING_SIZE> {
        let mut key = ArrayString::new();
        let _ = write!(&mut key, "splits_detailed_cp_{chapter}_{act}_{cp}");
        key
    }
    pub fn build_pos_key(&self, chapter: i32, act: i32) -> ArrayString<STRING_SIZE> {
        let mut key = ArrayString::new();
        let _ = write!(&mut key, "splits_detailed_pos_{chapter}_{act}");
        key
    }
    pub fn build_act_entry_key(&self, chapter: i32, act: i32) -> ArrayString<STRING_SIZE> {
        let mut key = ArrayString::new();
        let _ = write!(key, "splits_detailed_{chapter}_{act}_entry");
        key
    }
    pub fn build_act_entry_key_with_chapter_only(
        &self,
        chapter: i32,
        act: i32,
    ) -> ArrayString<STRING_SIZE> {
        // For chapters 5 and 7 which have entry splits that don't depend on an act number
        let act_number = if chapter == 5 || chapter == 7 { 1 } else { act };
        let mut key = ArrayString::new();
        let _ = write!(key, "splits_detailed_{chapter}_{act_number}_entry");
        key
    }

    pub fn setting_enabled(&self, key: &str) -> bool {
        let settings_map = Map::load();

        settings_map
            .get(key)
            .and_then(|value| value.get_bool())
            .unwrap_or(false)
    }

    pub fn check_rift_entry_setting(&self, rift: &TimeRift) -> bool {
        match rift {
            TimeRift::PurpleMafiaOfCooks => self.tr_purple_mafia_of_cooks_entry,
            TimeRift::PurpleDeadBirdStudio => self.tr_purple_dead_bird_studio_entry,
            TimeRift::PurpleSleepySubcon => self.tr_purple_sleepy_subcon_entry,
            TimeRift::PurpleAlpineSkyline => self.tr_purple_alpine_skyline_entry,
            TimeRift::PurpleDeepSea => self.tr_purple_deep_sea_entry,
            TimeRift::PurpleRumbiFactory => self.tr_purple_rumbi_factory_entry,
            TimeRift::PurpleTour => self.tr_purple_tour_entry,
            TimeRift::BlueSewers => self.tr_blue_sewers_entry,
            TimeRift::BlueBazaar => self.tr_blue_bazaar_entry,
            TimeRift::BlueOwlExpress => self.tr_blue_owl_express_entry,
            TimeRift::BlueMoon => self.tr_blue_moon_entry,
            TimeRift::BlueVillage => self.tr_blue_village_entry,
            TimeRift::BluePipe => self.tr_blue_pipe_entry,
            TimeRift::BlueTwilightBell => self.tr_blue_twilight_bell_entry,
            TimeRift::BlueCurlyTailTrail => self.tr_blue_curly_tail_trail_entry,
            TimeRift::BlueBalcony => self.tr_blue_balcony_entry,
            TimeRift::BlueLab => self.tr_blue_lab_entry,
            TimeRift::BlueGallery => self.tr_blue_gallery_entry,
        }
    }

    pub fn check_rift_checkpoint_setting(&self, rift: &TimeRift) -> bool {
        match rift {
            TimeRift::PurpleMafiaOfCooks => self.tr_purple_mafia_of_cooks_cp,
            TimeRift::PurpleDeadBirdStudio => self.tr_purple_dead_bird_studio_cp,
            TimeRift::PurpleSleepySubcon => self.tr_purple_sleepy_subcon_cp,
            TimeRift::PurpleAlpineSkyline => self.tr_purple_alpine_skyline_cp,
            TimeRift::PurpleDeepSea => self.tr_purple_deep_sea_cp,
            TimeRift::PurpleRumbiFactory => self.tr_purple_rumbi_factory_cp,
            TimeRift::PurpleTour => self.tr_purple_tour_cp,
            TimeRift::BlueSewers => self.tr_blue_sewers_cp,
            TimeRift::BlueBazaar => self.tr_blue_bazaar_cp,
            TimeRift::BlueOwlExpress => self.tr_blue_owl_express_cp,
            TimeRift::BlueMoon => self.tr_blue_moon_cp,
            TimeRift::BlueVillage => self.tr_blue_village_cp,
            TimeRift::BluePipe => self.tr_blue_pipe_cp,
            TimeRift::BlueTwilightBell => self.tr_blue_twilight_bell_cp,
            TimeRift::BlueCurlyTailTrail => self.tr_blue_curly_tail_trail_cp,
            TimeRift::BlueBalcony => self.tr_blue_balcony_cp,
            TimeRift::BlueLab => self.tr_blue_lab_cp,
            TimeRift::BlueGallery => self.tr_blue_gallery_cp,
        }
    }

    pub fn check_rift_time_piece_setting(&self, rift: &TimeRift) -> bool {
        match rift {
            TimeRift::PurpleMafiaOfCooks => self.tr_purple_mafia_of_cooks_tp,
            TimeRift::PurpleDeadBirdStudio => self.tr_purple_dead_bird_studio_tp,
            TimeRift::PurpleSleepySubcon => self.tr_purple_sleepy_subcon_tp,
            TimeRift::PurpleAlpineSkyline => self.tr_purple_alpine_skyline_tp,
            TimeRift::PurpleDeepSea => self.tr_purple_deep_sea_tp,
            TimeRift::PurpleRumbiFactory => self.tr_purple_rumbi_factory_tp,
            TimeRift::PurpleTour => self.tr_purple_tour_tp,
            TimeRift::BlueSewers => self.tr_blue_sewers_tp,
            TimeRift::BlueBazaar => self.tr_blue_bazaar_tp,
            TimeRift::BlueOwlExpress => self.tr_blue_owl_express_tp,
            TimeRift::BlueMoon => self.tr_blue_moon_tp,
            TimeRift::BlueVillage => self.tr_blue_village_tp,
            TimeRift::BluePipe => self.tr_blue_pipe_tp,
            TimeRift::BlueTwilightBell => self.tr_blue_twilight_bell_tp,
            TimeRift::BlueCurlyTailTrail => self.tr_blue_curly_tail_trail_tp,
            TimeRift::BlueBalcony => self.tr_blue_balcony_tp,
            TimeRift::BlueLab => self.tr_blue_lab_tp,
            TimeRift::BlueGallery => self.tr_blue_gallery_tp,
        }
    }

    pub fn load_quick_settings(&mut self) {
        let quick_setting = self.quick_settings_check.current;
        let enabled = match quick_setting {
            SettingQuickOptions::Waiting => return,
            SettingQuickOptions::CheckTimePieces
            | SettingQuickOptions::CheckActEntries
            | SettingQuickOptions::CheckRiftEntries => true,
            SettingQuickOptions::UncheckTimePieces
            | SettingQuickOptions::UncheckActEntries
            | SettingQuickOptions::UncheckRiftEntries => false,
        };

        let settings_map = Map::load();

        if matches!(
            quick_setting,
            SettingQuickOptions::CheckTimePieces | SettingQuickOptions::UncheckTimePieces
        ) {
            for key in [
                "splits_detailed_tp_1_1",
                "splits_detailed_tp_1_2",
                "splits_detailed_tp_1_3",
                "splits_detailed_tp_1_4",
                "splits_detailed_tp_1_5",
                "splits_detailed_tp_1_6",
                "splits_detailed_tp_1_7",
                "splits_detailed_tp_2_1",
                "splits_detailed_tp_2_2",
                "splits_detailed_tp_2_3",
                "splits_detailed_tp_2_4",
                "splits_detailed_tp_2_5",
                "splits_detailed_tp_2_6",
                "splits_detailed_tp_3_1",
                "splits_detailed_tp_3_2",
                "splits_detailed_tp_3_3",
                "splits_detailed_tp_3_4",
                "splits_detailed_tp_3_5",
                "splits_detailed_tp_3_6",
                "splits_detailed_tp_4",
                "splits_detailed_tp_5",
                "splits_detailed_tp_6_1",
                "splits_detailed_tp_6_2",
                "splits_detailed_tp_6_3",
                "splits_detailed_tp_7",
                "tr_blue_sewers_tp",
                "tr_blue_bazaar_tp",
                "tr_blue_owl_express_tp",
                "tr_blue_moon_tp",
                "tr_blue_village_tp",
                "tr_blue_pipe_tp",
                "tr_blue_twilight_bell_tp",
                "tr_blue_curly_tail_trail_tp",
                "tr_blue_balcony_tp",
                "tr_blue_lab_tp",
                "tr_blue_gallery_tp",
                "tr_purple_mafia_of_cooks_tp",
                "tr_purple_dead_bird_studio_tp",
                "tr_purple_sleepy_subcon_tp",
                "tr_purple_alpine_skyline_tp",
                "tr_purple_deep_sea_tp",
                "tr_purple_rumbi_factory_tp",
                "tr_purple_tour_tp",
            ] {
                settings_map.insert(key, enabled);
            }
        }

        if matches!(
            quick_setting,
            SettingQuickOptions::CheckActEntries | SettingQuickOptions::UncheckActEntries
        ) {
            for key in [
                "splits_detailed_entry_1_1",
                "splits_detailed_entry_1_2",
                "splits_detailed_entry_1_3",
                "splits_detailed_entry_1_4",
                "splits_detailed_entry_1_5",
                "splits_detailed_entry_1_6",
                "splits_detailed_entry_1_7",
                "splits_detailed_entry_2_1",
                "splits_detailed_entry_2_2",
                "splits_detailed_entry_2_3",
                "splits_detailed_entry_2_4",
                "splits_detailed_entry_2_5",
                "splits_detailed_entry_2_6",
                "splits_detailed_entry_3_1",
                "splits_detailed_entry_3_2",
                "splits_detailed_entry_3_3",
                "splits_detailed_entry_3_4",
                "splits_detailed_entry_3_5",
                "splits_detailed_entry_3_6",
                "splits_detailed_entry_4_99",
                "splits_detailed_entry_5_1",
                "splits_detailed_entry_6_1",
                "splits_detailed_entry_6_2",
                "splits_detailed_entry_6_3",
                "splits_detailed_entry_7_1",
            ] {
                settings_map.insert(key, enabled);
            }
        }

        if matches!(
            quick_setting,
            SettingQuickOptions::CheckRiftEntries | SettingQuickOptions::UncheckRiftEntries
        ) {
            for key in [
                "tr_blue_sewers_entry",
                "tr_blue_bazaar_entry",
                "tr_blue_owl_express_entry",
                "tr_blue_moon_entry",
                "tr_blue_village_entry",
                "tr_blue_pipe_entry",
                "tr_blue_twilight_bell_entry",
                "tr_blue_curly_tail_trail_entry",
                "tr_blue_balcony_entry",
                "tr_blue_lab_entry",
                "tr_blue_gallery_entry",
                "tr_purple_mafia_of_cooks_entry",
                "tr_purple_dead_bird_studio_entry",
                "tr_purple_sleepy_subcon_entry",
                "tr_purple_alpine_skyline_entry",
                "tr_purple_deep_sea_entry",
                "tr_purple_rumbi_factory_entry",
                "tr_purple_tour_entry",
            ] {
                settings_map.insert(key, enabled);
            }
        }

        settings_map.insert("quick_settings_check", 0);
        settings_map.store();
    }
}
