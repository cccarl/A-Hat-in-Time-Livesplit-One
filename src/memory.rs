use crate::PROCESS_NAME;
use asr::PointerSize::Bit64;
use asr::future::next_tick;
use asr::signature::Signature;
use asr::timer::{set_variable_float, set_variable_int};
use asr::watcher::{Pair, Watcher};
use asr::{Address, Process, print_message};

#[derive(Default)]
pub struct GameState {
    // internal
    sig_scan_addresses: SigScanAddresses,
    game_watchers: GameWatchers,

    // game vars
    pub timer_state: Pair<u32>,
    pub unpause_time: Pair<f64>,
    pub game_timer_is_paused: Pair<u32>,
    pub act_timer_is_paused: Pair<u32>,
    pub act_timer_is_visible: Pair<u32>,
    pub unpause_time_is_dirty: Pair<u32>,
    pub just_got_time_piece: Pair<u32>,
    /// updates on load screens only
    pub accum_game_time: Pair<f64>,
    /// updates on load screens only
    pub accum_act_time: Pair<f64>,
    /// the igt the player sees
    pub game_time: Pair<f64>,
    /// the act timer the player sees
    pub act_time: Pair<f64>,
    pub time_piece_count: Pair<i32>,

    pub chapter: Pair<i32>,
    pub act: Pair<i32>,
    pub checkpoint: Pair<i32>,
    pub yarn: Pair<i32>,

    pub hat_kid_pos: Pair<Vec3>,
}

#[derive(Default)]
struct GameWatchers {
    timer_state: Watcher<u32>,
    unpause_time: Watcher<f64>,
    game_timer_is_paused: Watcher<u32>,
    act_timer_is_paused: Watcher<u32>,
    act_timer_is_visible: Watcher<u32>,
    unpause_time_is_dirty: Watcher<u32>,
    just_got_time_piece: Watcher<u32>,
    accum_game_time: Watcher<f64>,
    accum_act_time: Watcher<f64>,
    game_time: Watcher<f64>,
    act_time: Watcher<f64>,
    time_piece_count: Watcher<i32>,

    chapter: Watcher<i32>,
    act: Watcher<i32>,
    checkpoint: Watcher<i32>,
    yarn: Watcher<i32>,

    hat_kid_pos: Watcher<Vec3>,
}

impl GameState {
    async fn try_new(process: &Process) -> Option<Self> {
        let sig_scan_addresses = SigScanAddresses::scan(process).await?;

        Some(Self {
            sig_scan_addresses,
            ..Default::default()
        })
    }

    /// Keeps retrying initialization until the signatures are available or
    /// the attached process closes.
    pub async fn new(process: &Process) -> Option<Self> {
        loop {
            if let Some(state) = Self::try_new(process).await {
                return Some(state);
            }

            if !process.is_open() {
                return None;
            }

            print_message("Signature initialization failed; retrying next tick.");
            next_tick().await;
        }
    }

    pub fn update(&mut self, process: &Process) {
        let timr_address = self.sig_scan_addresses.timr;

        if let Ok(struct_data) = process.read::<TimerDataStruct>(timr_address.add(0x4)) {
            self.timer_state = *self
                .game_watchers
                .timer_state
                .update_infallible(struct_data.timer_state);
            set_variable_int("Timer State", self.timer_state.current);

            self.unpause_time = *self
                .game_watchers
                .unpause_time
                .update_infallible(struct_data.unpause_time);
            set_variable_float("Unpause Time", self.unpause_time.current);

            self.game_timer_is_paused = *self
                .game_watchers
                .game_timer_is_paused
                .update_infallible(struct_data.game_timer_is_paused);
            set_variable_int("Game Timer Paused", self.game_timer_is_paused.current);

            self.act_timer_is_paused = *self
                .game_watchers
                .act_timer_is_paused
                .update_infallible(struct_data.act_timer_is_paused);
            set_variable_int("Act Timer Paused", self.act_timer_is_paused.current);

            self.act_timer_is_visible = *self
                .game_watchers
                .act_timer_is_visible
                .update_infallible(struct_data.act_timer_is_visible);
            set_variable_int("Act Timer Visible", self.act_timer_is_visible.current);

            self.unpause_time_is_dirty = *self
                .game_watchers
                .unpause_time_is_dirty
                .update_infallible(struct_data.unpause_time_is_dirty);
            set_variable_int("Unpause Time Is Dirty", self.unpause_time_is_dirty.current);

            self.just_got_time_piece = *self
                .game_watchers
                .just_got_time_piece
                .update_infallible(struct_data.just_got_time_piece);
            set_variable_int("Just Got Time Piece", self.just_got_time_piece.current);

            self.accum_game_time = *self
                .game_watchers
                .accum_game_time
                .update_infallible(struct_data.accum_game_time);
            set_variable_float("Accum Game Time", self.accum_game_time.current);

            self.accum_act_time = *self
                .game_watchers
                .accum_act_time
                .update_infallible(struct_data.accum_act_time);
            set_variable_float("Accum Act Time", self.accum_act_time.current);

            self.game_time = *self
                .game_watchers
                .game_time
                .update_infallible(struct_data.game_time);
            set_variable_float("Game Time", self.game_time.current);

            self.act_time = *self
                .game_watchers
                .act_time
                .update_infallible(struct_data.act_time);
            set_variable_float("Act Time", self.act_time.current);

            self.time_piece_count = *self
                .game_watchers
                .time_piece_count
                .update_infallible(struct_data.time_piece_count);
            set_variable_int("Time Piece Count", self.time_piece_count.current);
        }

        if let Some(save_data_address) = self.sig_scan_addresses.save_data_base {
            let chapter: Option<i32> = process
                .read_pointer_path(save_data_address, Bit64, &[0, 0x68, 0x108])
                .ok();
            if let Some(pair) = self.game_watchers.chapter.update(chapter) {
                self.chapter = *pair;
                set_variable_int("Chapter", pair.current);
            }

            let act: Option<i32> = process
                .read_pointer_path(save_data_address, Bit64, &[0, 0x68, 0x10C])
                .ok();
            if let Some(pair) = self.game_watchers.act.update(act) {
                self.act = *pair;
                set_variable_int("Act", pair.current);
            }

            let checkpoint: Option<i32> = process
                .read_pointer_path(save_data_address, Bit64, &[0, 0x68, 0x110])
                .ok();
            if let Some(pair) = self.game_watchers.checkpoint.update(checkpoint) {
                self.checkpoint = *pair;
                set_variable_int("Checkpoint", pair.current);
            }

            let yarn: Option<i32> = process
                .read_pointer_path(save_data_address, Bit64, &[0, 0x68, 0xF0])
                .ok();
            if let Some(pair) = self.game_watchers.yarn.update(yarn) {
                self.yarn = *pair;
                set_variable_int("Yarn", pair.current);
            }
        }

        if let Some(actors_address) = self.sig_scan_addresses.actors_base
            && let Some(hat_kid_pos_offset) = self.sig_scan_addresses.hat_kid_pos_offset_add
        {
            let hat_kid_offset_res = process.read::<i32>(hat_kid_pos_offset);

            if let Ok(hat_kid_offset) = hat_kid_offset_res {
                let x: Option<f32> = process
                    .read_pointer_path(
                        actors_address,
                        Bit64,
                        &[0, 0x6DC, 0x00, 0x68, hat_kid_offset as u64, 0x80],
                    )
                    .ok();
                let y: Option<f32> = process
                    .read_pointer_path(
                        actors_address,
                        Bit64,
                        &[0, 0x6DC, 0x00, 0x68, hat_kid_offset as u64, 0x84],
                    )
                    .ok();
                let z: Option<f32> = process
                    .read_pointer_path(
                        actors_address,
                        Bit64,
                        &[0, 0x6DC, 0x00, 0x68, hat_kid_offset as u64, 0x88],
                    )
                    .ok();

                // only update if the 3 reads worked
                if let Some(x) = x
                    && let Some(y) = y
                    && let Some(z) = z
                {
                    self.hat_kid_pos =
                        *self
                            .game_watchers
                            .hat_kid_pos
                            .update_infallible(Vec3 { x, y, z });
                    set_variable_float("X", x);
                    set_variable_float("Y", y);
                    set_variable_float("Z", z);
                }
            }
        }
    }
}

#[repr(C, packed(4))]
#[derive(Clone, Copy, bytemuck::Zeroable, bytemuck::Pod)]
struct TimerDataStruct {
    timer_state: u32,
    unpause_time: f64,

    game_timer_is_paused: u32,
    act_timer_is_paused: u32,
    act_timer_is_visible: u32,
    unpause_time_is_dirty: u32,
    just_got_time_piece: u32,

    accum_game_time: f64,
    accum_act_time: f64,
    game_time: f64,
    act_time: f64,
    time_piece_count: i32,
}

#[derive(Default, Copy, Clone)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

#[derive(Default)]
struct SigScanAddresses {
    timr: Address,
    // may not always work
    save_data_base: Option<Address>,
    actors_base: Option<Address>,
    hat_kid_pos_offset_add: Option<Address>,
}

impl SigScanAddresses {
    async fn scan(process: &Process) -> Option<Self> {
        print_message("Starting the signature scans...");

        let timr = Self::scan_direct(
            process,
            Signature::<76>::new(concat!(
                "54 49 4D 52",             // TIMR
                "?? ?? ?? ??",             // timerState
                "?? ?? ?? ?? ?? ?? ?? ??", // unpauseTime
                "?? ?? ?? ??",             // gameTimerIsPaused
                "?? ?? ?? ??",             // actTimerIsPaused
                "?? ?? ?? ??",             // actTimerIsVisible
                "?? ?? ?? ??",             // unpauseTimeIsDirty
                "?? ?? ?? ??",             // justGotTimePiece
                "?? ?? ?? ?? ?? ?? ?? ??", // gameTime
                "?? ?? ?? ?? ?? ?? ?? ??", // actTime
                "?? ?? ?? ?? ?? ?? ?? ??", // realGameTime
                "?? ?? ?? ?? ?? ?? ?? ??", // realActTime
                "?? ?? ?? ??",             // timePieceCount
                "45 4E 44 20"              // END
            )),
            0,
        );
        next_tick().await;

        // for DLC patches before ~2022
        let save_data_base = Self::scan_rel(
            process,
            Signature::<16>::new("48 8B 05 ?? ?? ?? ?? 48 8B 74 24 ?? 48 83 C4 50"),
            3,
        );

        next_tick().await;
        if save_data_base.is_some() {
            print_message("Found save data address!");
        }

        let actors_base = Self::scan_rel(
            process,
            Signature::<17>::new("48 8B 05 ?? ?? ?? ?? 81 88 ?? ?? ?? ?? 00 00 80 00"),
            3,
        );

        next_tick().await;
        if actors_base.is_some() {
            print_message("Found actors adress!");
        }

        let hat_kid_pos_offset = Self::scan_direct(
            process,
            Signature::<14>::new("48 8B 81 ?? ?? ?? ?? 4C 8D 80 ?? ?? ?? ??"),
            3,
        );

        next_tick().await;
        if hat_kid_pos_offset.is_some() {
            print_message("Found hat kid pos offset address!");
        }

        Some(Self {
            timr: timr?,
            save_data_base,
            actors_base,
            hat_kid_pos_offset_add: hat_kid_pos_offset,
        })
    }

    /// Finds a RIP-relative global pointer referenced by an instruction.
    fn scan_rel<const N: usize>(
        process: &Process,
        signature: Signature<N>,
        displacement_offset: u64,
    ) -> Option<Address> {
        let module_match = process
            .get_module_range(PROCESS_NAME)
            .ok()
            .and_then(|(base, size)| signature.scan_process_range(process, (base, size)));

        let instruction = module_match.or_else(|| {
            // fallback to read ALL memory ranges, not just the reported module
            process.memory_ranges().find_map(|range| {
                let base = range.address().ok()?;
                let size = range.size().ok()?;
                signature.scan_process_range(process, (base, size))
            })
        })?;

        let displacement: i32 = process.read(instruction + displacement_offset).ok()?;

        Some(
            instruction
                .add(displacement_offset)
                .add(4u64)
                .add_signed(i64::from(displacement)),
        )
    }

    /// Scans memory pages to find the signature and returns the found address.
    fn scan_direct<const N: usize>(
        process: &Process,
        signature: Signature<N>,
        displacement_offset: u64,
    ) -> Option<Address> {
        let module_match = process
            .get_module_range(PROCESS_NAME)
            .ok()
            .and_then(|(base, size)| signature.scan_process_range(process, (base, size)));

        let instruction = module_match.or_else(|| {
            // fallback to read ALL memory ranges, not just the reported module
            process.memory_ranges().find_map(|range| {
                let base = range.address().ok()?;
                let size = range.size().ok()?;
                signature.scan_process_range(process, (base, size))
            })
        })?;

        Some(instruction.add(displacement_offset))
    }
}
