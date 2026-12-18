//! Speedhack detection by clock drift.
//!
//! The adapter feeds the engine's *unscaled* frame delta every frame. The
//! detector compares game time against the monotonic clock, and the
//! monotonic clock against wall-clock time, over a short sliding window (so
//! time banked during a pause cannot hide a speedup that follows it).
//!
//! - Game time running faster than real time means the engine's timer is
//!   being sped up.
//! - The monotonic clock running faster than wall time means
//!   `QueryPerformanceCounter`/`clock_gettime` itself is hooked, which is how
//!   most speedhack tools work.
//!
//! Game time running *slower* than real time is normal (pauses, hitches,
//! clamped deltas) and is never flagged. A hook that slows every clock at
//! once cannot be seen from inside the process: use server-side timing too.

use std::collections::VecDeque;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// Clock sources the detector compares. Both return seconds from an
/// arbitrary, fixed origin.
pub trait Clock {
    /// Monotonic clock (`QueryPerformanceCounter`, `CLOCK_MONOTONIC`).
    fn mono_secs(&self) -> f64;
    /// Wall-clock time; may jump when the user or NTP changes it.
    fn wall_secs(&self) -> f64;
}

/// The real OS clocks.
#[derive(Debug, Clone, Copy)]
pub struct SystemClocks {
    origin: Instant,
}

impl Default for SystemClocks {
    fn default() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Clock for SystemClocks {
    fn mono_secs(&self) -> f64 {
        self.origin.elapsed().as_secs_f64()
    }

    fn wall_secs(&self) -> f64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    }
}

/// Detector settings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriftConfig {
    /// Seconds of real time to observe before judging.
    pub min_window_secs: f64,
    /// Length of the sliding window, in seconds of real time. Shorter
    /// windows react faster; longer ones tolerate more frame jitter.
    pub window_secs: f64,
    /// Highest allowed clock ratio; `1.10` allows 10% drift.
    pub max_ratio: f64,
}

impl Default for DriftConfig {
    fn default() -> Self {
        Self {
            min_window_secs: 3.0,
            window_secs: 5.0,
            max_ratio: 1.10,
        }
    }
}

/// Outcome of a single [`DriftDetector::tick`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DriftStatus {
    /// Not enough time observed in the current window yet.
    Warmup,
    /// Clocks agree within tolerance.
    Ok,
    /// Game time is running faster than the monotonic clock.
    GameClockFast { ratio: f64 },
    /// The monotonic clock is running faster than wall-clock time.
    SystemClockFast { ratio: f64 },
    /// The delta passed in was negative, NaN or infinite.
    InvalidDelta,
}

impl DriftStatus {
    pub fn is_suspicious(&self) -> bool {
        matches!(
            self,
            Self::GameClockFast { .. } | Self::SystemClockFast { .. } | Self::InvalidDelta
        )
    }
}

/// Rolling-window clock drift detector. Create one per game session.
#[derive(Debug, Clone)]
pub struct DriftDetector<C: Clock = SystemClocks> {
    cfg: DriftConfig,
    clock: C,
    game_total: f64,
    /// Checkpoints inside the window, oldest first.
    samples: VecDeque<Sample>,
}

#[derive(Debug, Clone, Copy)]
struct Sample {
    mono: f64,
    wall: f64,
    game: f64,
}

/// Minimum spacing between checkpoints, to bound memory at high frame rates.
const SAMPLE_SPACING_SECS: f64 = 0.1;

impl DriftDetector<SystemClocks> {
    /// A detector on the real OS clocks.
    pub fn new(cfg: DriftConfig) -> Self {
        Self::with_clock(cfg, SystemClocks::default())
    }
}

impl Default for DriftDetector<SystemClocks> {
    fn default() -> Self {
        Self::new(DriftConfig::default())
    }
}

impl<C: Clock> DriftDetector<C> {
    /// A detector on a custom clock source.
    pub fn with_clock(cfg: DriftConfig, clock: C) -> Self {
        let mut det = Self {
            cfg,
            clock,
            game_total: 0.0,
            samples: VecDeque::new(),
        };
        det.restart();
        det
    }

    fn now(&self) -> Sample {
        Sample {
            mono: self.clock.mono_secs(),
            wall: self.clock.wall_secs(),
            game: self.game_total,
        }
    }

    fn restart(&mut self) {
        self.samples.clear();
        let now = self.now();
        self.samples.push_back(now);
    }

    /// Feeds one frame's unscaled delta time, in seconds.
    pub fn tick(&mut self, game_delta_secs: f64) -> DriftStatus {
        if !game_delta_secs.is_finite() || game_delta_secs < 0.0 {
            return DriftStatus::InvalidDelta;
        }
        self.game_total += game_delta_secs;
        let now = self.now();

        let last = *self.samples.back().expect("window is never empty");
        if now.wall < last.wall {
            // Wall clock moved backwards (user or NTP change): start over.
            self.restart();
            return DriftStatus::Warmup;
        }
        if now.mono - last.mono >= SAMPLE_SPACING_SECS {
            self.samples.push_back(now);
        }
        // Keep the oldest sample that still covers a full window.
        while self.samples.len() > 1 && now.mono - self.samples[1].mono >= self.cfg.window_secs {
            self.samples.pop_front();
        }

        let oldest = self.samples[0];
        let mono = now.mono - oldest.mono;
        if mono < self.cfg.min_window_secs {
            return DriftStatus::Warmup;
        }
        self.evaluate(mono, now.wall - oldest.wall, now.game - oldest.game)
    }

    fn evaluate(&self, mono: f64, wall: f64, game: f64) -> DriftStatus {
        let game_ratio = game / mono;
        if game_ratio > self.cfg.max_ratio {
            return DriftStatus::GameClockFast { ratio: game_ratio };
        }
        // A wall-clock jump forward only lowers this ratio, so it is safe.
        if wall > 0.0 {
            let sys_ratio = mono / wall;
            if sys_ratio > self.cfg.max_ratio {
                return DriftStatus::SystemClockFast { ratio: sys_ratio };
            }
        }
        DriftStatus::Ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::rc::Rc;

    /// Manually driven clocks, so tests control real time and wall time
    /// independently (the way a speedhack desyncs them).
    #[derive(Default)]
    struct FakeClock {
        mono: Cell<f64>,
        wall: Cell<f64>,
    }

    impl Clock for Rc<FakeClock> {
        fn mono_secs(&self) -> f64 {
            self.mono.get()
        }
        fn wall_secs(&self) -> f64 {
            self.wall.get()
        }
    }

    struct Sim {
        det: DriftDetector<Rc<FakeClock>>,
        clock: Rc<FakeClock>,
    }

    impl Sim {
        fn new() -> Self {
            let clock = Rc::new(FakeClock::default());
            let det = DriftDetector::with_clock(DriftConfig::default(), clock.clone());
            Self { det, clock }
        }

        /// Plays `secs` of real time at 60 fps. Each frame the monotonic
        /// clock moves by `dt * mono_rate`, the wall clock by `dt`, and the
        /// game reports `dt * game_rate`. Returns the last status.
        fn play(&mut self, secs: f64, mono_rate: f64, game_rate: f64) -> DriftStatus {
            let dt = 1.0 / 60.0;
            let mut status = DriftStatus::Warmup;
            for _ in 0..(secs / dt).round() as usize {
                self.clock.mono.set(self.clock.mono.get() + dt * mono_rate);
                self.clock.wall.set(self.clock.wall.get() + dt);
                status = self.det.tick(dt * game_rate);
            }
            status
        }
    }

    #[test]
    fn warms_up_before_judging() {
        let mut sim = Sim::new();
        assert_eq!(sim.play(1.0, 1.0, 5.0), DriftStatus::Warmup);
    }

    #[test]
    fn honest_play_is_ok() {
        let mut sim = Sim::new();
        assert_eq!(sim.play(10.0, 1.0, 1.0), DriftStatus::Ok);
    }

    #[test]
    fn flags_game_timer_speedhack() {
        let mut sim = Sim::new();
        let status = sim.play(5.0, 1.0, 2.0);
        assert!(
            matches!(status, DriftStatus::GameClockFast { ratio } if (ratio - 2.0).abs() < 0.05),
            "{status:?}"
        );
    }

    #[test]
    fn flags_hooked_system_timer() {
        // QueryPerformanceCounter-style hook: monotonic clock and game both
        // run 2x, only the wall clock is honest.
        let mut sim = Sim::new();
        let status = sim.play(5.0, 2.0, 2.0);
        assert!(
            matches!(status, DriftStatus::SystemClockFast { ratio } if (ratio - 2.0).abs() < 0.05),
            "{status:?}"
        );
    }

    #[test]
    fn small_jitter_is_tolerated() {
        let mut sim = Sim::new();
        assert_eq!(sim.play(10.0, 1.0, 1.05), DriftStatus::Ok);
    }

    #[test]
    fn pause_and_slowdown_are_fine() {
        let mut sim = Sim::new();
        assert_eq!(sim.play(10.0, 1.0, 0.0), DriftStatus::Ok);
        assert_eq!(sim.play(10.0, 1.0, 0.5), DriftStatus::Ok);
    }

    #[test]
    fn early_pause_cannot_hide_later_speedhack() {
        let mut sim = Sim::new();
        sim.play(40.0, 1.0, 0.0); // long pause banks "free" game time
        assert!(sim.play(5.0, 1.0, 2.0).is_suspicious());
    }

    #[test]
    fn wall_clock_jumping_back_restarts_window() {
        let mut sim = Sim::new();
        sim.play(5.0, 1.0, 1.0);
        sim.clock.wall.set(sim.clock.wall.get() - 3600.0);
        assert_eq!(sim.det.tick(1.0 / 60.0), DriftStatus::Warmup);
        assert_eq!(sim.play(5.0, 1.0, 1.0), DriftStatus::Ok);
    }

    #[test]
    fn wall_clock_jumping_forward_is_not_flagged() {
        let mut sim = Sim::new();
        sim.play(5.0, 1.0, 1.0);
        sim.clock.wall.set(sim.clock.wall.get() + 3600.0);
        assert_eq!(sim.play(1.0, 1.0, 1.0), DriftStatus::Ok);
    }

    #[test]
    fn rejects_bad_deltas() {
        let mut sim = Sim::new();
        for bad in [-1.0, f64::NAN, f64::INFINITY] {
            assert_eq!(sim.det.tick(bad), DriftStatus::InvalidDelta);
        }
    }

    #[test]
    fn real_clocks_report_honest_play() {
        // The production clock source, driven by real sleeps.
        let mut det = DriftDetector::new(DriftConfig {
            min_window_secs: 0.2,
            ..DriftConfig::default()
        });
        let start = std::time::Instant::now();
        let mut last = start;
        let mut status = DriftStatus::Warmup;
        while start.elapsed().as_secs_f64() < 0.4 {
            std::thread::sleep(std::time::Duration::from_millis(16));
            let now = std::time::Instant::now();
            status = det.tick((now - last).as_secs_f64());
            last = now;
        }
        assert_eq!(status, DriftStatus::Ok);
    }
}
