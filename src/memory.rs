use crate::PROCESS_NAME;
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
            let timer_state_pair = self
                .game_watchers
                .timer_state
                .update_infallible(struct_data.timer_state);
            self.timer_state = *timer_state_pair;
            set_variable_int("Timer State", timer_state_pair.current);

            let unpause_time_pair = self
                .game_watchers
                .unpause_time
                .update_infallible(struct_data.unpause_time);
            self.unpause_time = *unpause_time_pair;
            set_variable_float("Unpause Time", unpause_time_pair.current);

            let game_timer_is_paused_pair = self
                .game_watchers
                .game_timer_is_paused
                .update_infallible(struct_data.game_timer_is_paused);
            self.game_timer_is_paused = *game_timer_is_paused_pair;
            set_variable_int("Game Timer Paused", game_timer_is_paused_pair.current);

            let act_timer_is_paused_pair = self
                .game_watchers
                .act_timer_is_paused
                .update_infallible(struct_data.act_timer_is_paused);
            self.act_timer_is_paused = *act_timer_is_paused_pair;
            set_variable_int("Act Timer Paused", act_timer_is_paused_pair.current);

            let act_timer_is_visible_pair = self
                .game_watchers
                .act_timer_is_visible
                .update_infallible(struct_data.act_timer_is_visible);
            self.act_timer_is_visible = *act_timer_is_visible_pair;
            set_variable_int("Act Timer Visible", act_timer_is_visible_pair.current);

            let unpause_time_is_dirty_pair = self
                .game_watchers
                .unpause_time_is_dirty
                .update_infallible(struct_data.unpause_time_is_dirty);
            self.unpause_time_is_dirty = *unpause_time_is_dirty_pair;
            set_variable_int("Unpause Time Is Dirty", unpause_time_is_dirty_pair.current);

            let just_got_time_piece_pair = self
                .game_watchers
                .just_got_time_piece
                .update_infallible(struct_data.just_got_time_piece);
            self.just_got_time_piece = *just_got_time_piece_pair;
            set_variable_int("Just Got Time Piece", just_got_time_piece_pair.current);

            let accum_game_time_pair = self
                .game_watchers
                .accum_game_time
                .update_infallible(struct_data.accum_game_time);
            self.accum_game_time = *accum_game_time_pair;
            set_variable_float("Accum Game Time", accum_game_time_pair.current);

            let accum_act_time_pair = self
                .game_watchers
                .accum_act_time
                .update_infallible(struct_data.accum_act_time);
            self.accum_act_time = *accum_act_time_pair;
            set_variable_float("Accum Act Time", accum_act_time_pair.current);

            let game_time_pair = self
                .game_watchers
                .game_time
                .update_infallible(struct_data.game_time);
            self.game_time = *game_time_pair;
            set_variable_float("Game Time", game_time_pair.current);

            let act_time_pair = self
                .game_watchers
                .act_time
                .update_infallible(struct_data.act_time);
            self.act_time = *act_time_pair;
            set_variable_float("Act Time", act_time_pair.current);

            let time_piece_count_pair = self
                .game_watchers
                .time_piece_count
                .update_infallible(struct_data.time_piece_count);
            self.time_piece_count = *time_piece_count_pair;
            set_variable_int("Time Piece Count", time_piece_count_pair.current);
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

#[derive(Default)]
struct SigScanAddresses {
    timr: Address,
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
        );
        next_tick().await;

        Some(Self { timr: timr? })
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
    fn scan_direct<const N: usize>(process: &Process, signature: Signature<N>) -> Option<Address> {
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

        Some(instruction)
    }
}
