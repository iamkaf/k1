use std::time::Duration;

use web_time::Instant;

const DEFAULT_UPDATES_PER_SECOND: u32 = 60;
const MAX_FRAME_DELTA: Duration = Duration::from_millis(250);
const MAX_UPDATES_PER_FRAME: u32 = 8;

/// A deterministic fixed-step simulation clock with bounded catch-up work.
#[derive(Debug)]
pub struct FixedStepClock {
    step: Duration,
    last_time: Instant,
    accumulator: Duration,
}

/// Timing information for one rendered frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameStep {
    pub updates: u32,
    pub interpolation_alpha: f32,
    pub clamped_delta: Duration,
    pub was_clamped: bool,
}

/// Invalid fixed-step clock configuration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TimeError {
    ZeroUpdatesPerSecond,
}

impl std::fmt::Display for TimeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroUpdatesPerSecond => {
                formatter.write_str("updates per second must be non-zero")
            }
        }
    }
}

impl std::error::Error for TimeError {}

impl Default for FixedStepClock {
    fn default() -> Self {
        match Self::new(DEFAULT_UPDATES_PER_SECOND) {
            Ok(clock) => clock,
            Err(error) => unreachable!("valid default clock rate: {error}"),
        }
    }
}

impl FixedStepClock {
    /// Creates a clock starting at the current instant.
    pub fn new(updates_per_second: u32) -> Result<Self, TimeError> {
        Self::starting_at(updates_per_second, Instant::now())
    }

    fn starting_at(updates_per_second: u32, now: Instant) -> Result<Self, TimeError> {
        if updates_per_second == 0 {
            return Err(TimeError::ZeroUpdatesPerSecond);
        }

        Ok(Self {
            step: Duration::from_secs_f64(1.0 / f64::from(updates_per_second)),
            last_time: now,
            accumulator: Duration::ZERO,
        })
    }

    /// Advances the clock and reports how many fixed updates should run.
    pub fn advance(&mut self, now: Instant) -> FrameStep {
        let elapsed = now.saturating_duration_since(self.last_time);
        self.last_time = now;

        let was_clamped = elapsed > MAX_FRAME_DELTA;
        let clamped_delta = elapsed.min(MAX_FRAME_DELTA);
        self.accumulator += clamped_delta;

        let available_updates = (self.accumulator.as_nanos() / self.step.as_nanos()) as u32;
        let updates = available_updates.min(MAX_UPDATES_PER_FRAME);

        if available_updates > MAX_UPDATES_PER_FRAME {
            // Drop stale whole steps while retaining interpolation continuity.
            self.accumulator =
                Duration::from_nanos((self.accumulator.as_nanos() % self.step.as_nanos()) as u64);
        } else {
            self.accumulator -= self.step * updates;
        }

        let interpolation_alpha = (self.accumulator.as_secs_f64() / self.step.as_secs_f64()) as f32;

        FrameStep {
            updates,
            interpolation_alpha,
            clamped_delta,
            was_clamped,
        }
    }

    /// Discards accumulated and elapsed time at a lifecycle boundary.
    pub fn reset(&mut self, now: Instant) {
        self.last_time = now;
        self.accumulator = Duration::ZERO;
    }

    /// Duration of one fixed simulation update.
    pub fn step(&self) -> Duration {
        self.step
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clock_at(now: Instant) -> FixedStepClock {
        FixedStepClock::starting_at(60, now).expect("60 Hz is valid")
    }

    #[test]
    fn rejects_zero_updates_per_second() {
        assert_eq!(
            FixedStepClock::new(0).expect_err("zero must be rejected"),
            TimeError::ZeroUpdatesPerSecond
        );
    }

    #[test]
    fn produces_no_update_before_complete_step() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        assert_eq!(clock.advance(start + clock.step() / 2).updates, 0);
    }

    #[test]
    fn produces_one_update_at_complete_step() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        assert_eq!(clock.advance(start + clock.step()).updates, 1);
    }

    #[test]
    fn produces_multiple_updates_for_larger_delta() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        assert_eq!(clock.advance(start + clock.step() * 3).updates, 3);
    }

    #[test]
    fn retains_fractional_remainder() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        let frame = clock.advance(start + clock.step() + clock.step() / 2);
        assert_eq!(frame.updates, 1);
        assert!((frame.interpolation_alpha - 0.5).abs() < 0.0001);
    }

    #[test]
    fn clamps_large_frame_delta() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        let frame = clock.advance(start + Duration::from_secs(10));
        assert_eq!(frame.clamped_delta, MAX_FRAME_DELTA);
        assert!(frame.was_clamped);
    }

    #[test]
    fn respects_maximum_updates_per_frame() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        assert_eq!(
            clock.advance(start + Duration::from_millis(250)).updates,
            MAX_UPDATES_PER_FRAME
        );
    }

    #[test]
    fn reset_discards_stale_elapsed_time() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        let resumed = start + Duration::from_secs(10);
        clock.reset(resumed);
        assert_eq!(clock.advance(resumed).updates, 0);
    }

    #[test]
    fn interpolation_stays_in_half_open_unit_range() {
        let start = Instant::now();
        let mut clock = clock_at(start);
        for milliseconds in [1, 16, 17, 100, 250, 10_000] {
            clock.reset(start);
            let alpha = clock
                .advance(start + Duration::from_millis(milliseconds))
                .interpolation_alpha;
            assert!((0.0..1.0).contains(&alpha), "alpha was {alpha}");
        }
    }
}
