use asr::settings::{Gui, gui::Title};

#[derive(Gui, Copy, Clone, Default, PartialEq, core::cmp::Eq)]
pub enum TimerMode {
    /// Full Game
    #[default]
    FullGame,

    /// Individual Level
    IL,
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
    #[default = false]
    /// Delayed Time Piece
    ///
    /// Triggers on the loading screen after getting the time piece.
    pub splits_detailed_tp_1_1_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_1_2_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_1_3_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_1_4_delayed: bool,

    #[heading_level = 2]
    /// Cheating The Race
    _split_detailed_act_1_5: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_5: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_5: bool,
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_1_5_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_1_6_delayed: bool,

    #[heading_level = 2]
    /// The Golden Vault
    _split_detailed_act_1_7: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_1_7: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_1_7: bool,
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_1_7_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_2_1_delayed: bool,

    #[heading_level = 2]
    /// Murder on the Owl Express
    _split_detailed_act_2_2: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_2: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_2: bool,
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_2_2_delayed: bool,

    #[heading_level = 2]
    /// Picture Perfect
    _split_detailed_act_2_3: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_2_3: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_2_3: bool,
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_2_3_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_2_4_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_2_5_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_2_6_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_3_1_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_3_2_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_3_3_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_3_4_delayed: bool,

    #[heading_level = 2]
    /// Mail Delivery Service
    _split_detailed_act_3_5: Title,

    #[default = false]
    /// Act Entry
    pub splits_detailed_entry_3_5: bool,
    #[default = true]
    /// Time Piece
    pub splits_detailed_tp_3_5: bool,
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_3_5_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_3_6_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_6_1_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_6_2_delayed: bool,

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
    #[default = false]
    /// Delayed Time Piece
    pub splits_detailed_tp_6_3_delayed: bool,

    #[heading_level = 1]
    /// Nyakuza Metro
    _split_detailed_act_7_1: Title,

    #[default = false]
    /// Any Act Entry
    pub splits_detailed_entry_7_1: bool,
    #[default = true]
    /// Time Pieces
    pub splits_detailed_tp_7: bool,
}
