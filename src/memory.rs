use crate::PROCESS_NAME;
use asr::future::next_tick;
use asr::signature::Signature;
use asr::timer::set_variable_float;
use asr::watcher::{Pair, Watcher};
use asr::{Address, Process, print_message};

#[derive(Default)]
pub struct GameState {
    // internal
    sig_scan_addresses: SigScanAddresses,
    game_watchers: GameWatchers,

    // game vars
    pub timer_state: Pair<bool>,
    pub unpause_time: Pair<f64>,
    pub game_timer_is_paused: Pair<bool>,
    pub act_timer_is_paused: Pair<bool>,
    pub act_timer_is_visible: Pair<bool>,
    pub unpause_time_is_dirty: Pair<bool>,
    pub just_got_time_piece: Pair<bool>,
    pub fake_game_time: Pair<f64>,
    pub fake_act_time: Pair<f64>,
    pub game_time: Pair<f64>,
    pub act_time: Pair<f64>,
    pub time_piece_count: Pair<i32>,
}

#[derive(Default)]
struct GameWatchers {
    timer_state: Watcher<bool>,
    unpause_time: Watcher<f64>,
    game_timer_is_paused: Watcher<bool>,
    act_timer_is_paused: Watcher<bool>,
    act_timer_is_visible: Watcher<bool>,
    unpause_time_is_dirty: Watcher<bool>,
    just_got_time_piece: Watcher<bool>,
    fake_game_time: Watcher<f64>,
    fake_act_time: Watcher<f64>,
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

        let game_time_res = process.read::<f64>(timr_address.add(0x34));
        if let Ok(val) = game_time_res {
            let game_time_pair = self.game_watchers.game_time.update_infallible(val);
            self.game_time = *game_time_pair;
        }

        let act_time_res = process.read::<f64>(timr_address.add(0x3C));
        if let Ok(val) = act_time_res {
            let act_time_pair = self.game_watchers.act_time.update_infallible(val);
            self.act_time = *act_time_pair;
        }
    }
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
