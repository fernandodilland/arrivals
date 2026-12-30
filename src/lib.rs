//! Random arrival times for load tests and simulations, with a rate that changes: ramps, steps, peaks
//! and whole days.
//!
//! ```
//! use arrivals::Profile;
//! use std::time::Duration;
//! use tokio::time::{Instant, sleep_until};
//!
//! # async fn request() {}
//! # #[tokio::main(flavor = "current_thread", start_paused = true)]
//! # async fn main() -> Result<(), arrivals::Error> {
//! # let mut count = 0;
//! // 5 per second, with a peak of 100 per second that lasts 10 seconds.
//! let points = [(0, 5.0), (60, 5.0), (60, 100.0), (70, 100.0), (70, 5.0), (120, 5.0)];
//! let profile = Profile::new(points.map(|(at, rate)| (Duration::from_secs(at), rate)))?;
//!
//! let start = Instant::now();
//! for at in profile.random(rand::rng()) {
//!     sleep_until(start + at).await;
//!     tokio::spawn(request());
//! #   count += 1;
//! }
//! # assert!((1_300..1_800).contains(&count));
//! # Ok(())
//! # }
//! ```
//!
//! The usual way is to wait `-ln(u) / rate`, with the current rate. That is right only if the rate never
//! changes: when it is low, a single wait can jump over a whole peak.
//!
//! # Method
//!
//! The arrivals are a Poisson process with a rate that changes. The area under the rate between one
//! arrival and the next follows an exponential distribution with a mean of 1. So it draws that area, and
//! finds the moment when it is reached: E. Çinlar, "Introduction to Stochastic Processes", 1975. Between
//! two points the rate is a straight line, which has an exact solution. Each arrival takes one random
//! number.
//!
//! # What it does not do
//!
//! It only says when: it does not send requests or look at the clock.
//!
//! Each arrival is independent of the others. Real traffic is more clustered, because the same person
//! makes several requests in a row, or tries again after an error.

mod error;
mod walk;

use std::collections::BTreeMap;
use std::ops::Range;
use std::sync::Arc;
use std::time::Duration;

use rand_core::Rng;

pub use error::Error;
pub use walk::{Even, Random};

/// How the rate of arrivals changes over time.
///
/// Clones are cheap: they share the same points.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    /// Only the ones where there can be arrivals.
    segments: Arc<[Segment]>,
    /// How many arrivals are expected in all of them.
    total: f64,
    length: Duration,
    is_repeated: bool,
}

/// A part where the rate is a straight line.
#[derive(Debug, Clone, PartialEq)]
struct Segment {
    start: Duration,
    /// It is not part of the segment.
    end: Duration,
    /// In seconds.
    length: f64,
    /// The rates at the start and at the end.
    from: f64,
    to: f64,
    /// How many arrivals are expected.
    count: f64,
}

impl Segment {
    fn new(start: (Duration, f64), end: (Duration, f64)) -> Self {
        let length = end.0.saturating_sub(start.0).as_secs_f64();
        Self {
            start: start.0,
            end: end.0,
            length,
            from: start.1,
            to: end.1,
            count: (start.1 / 2.0 + end.1 / 2.0) * length,
        }
    }

    /// The second when this many arrivals are expected. They are not more than `self.count`.
    fn when(&self, count: f64) -> f64 {
        if count <= 0.0 {
            return 0.0;
        }
        let slope = (self.to - self.from) / self.length;
        let square = self.from * self.from + 2.0 * slope * count;
        // The usual formula subtracts two numbers that are almost equal if the slope is small. Near the
        // end, rounding can go past it.
        (2.0 * count / (self.from + square.max(0.0).sqrt())).min(self.length)
    }

    /// How many arrivals are expected between two moments of the profile.
    fn between(&self, from: Duration, to: Duration) -> f64 {
        let (from, to) = (
            from.clamp(self.start, self.end),
            to.clamp(self.start, self.end),
        );
        let rate = |at: Duration| {
            let part = at.saturating_sub(self.start).as_secs_f64() / self.length;
            self.from + (self.to - self.from) * part
        };
        (rate(from) / 2.0 + rate(to) / 2.0) * to.saturating_sub(from).as_secs_f64()
    }
}

impl Profile {
    /// Joins points with straight lines. Each point is a moment and its rate, in arrivals per second.
    ///
    /// Two points at the same moment are a jump. Before the first point there are no arrivals.
    ///
    /// # Errors
    ///
    /// If there are fewer than two points, they are out of order, or a rate is negative or not finite.
    pub fn new(points: impl IntoIterator<Item = (Duration, f64)>) -> Result<Self, Error> {
        let mut segments = Vec::new();
        let mut last: Option<(Duration, f64)> = None;
        for (index, point) in points.into_iter().enumerate() {
            if !(point.1 >= 0.0 && point.1.is_finite()) {
                return Err(Error::Rate(index));
            }
            if let Some(last) = last {
                if point.0 < last.0 {
                    return Err(Error::Order(index));
                }
                segments.push(Segment::new(last, point));
            }
            last = Some(point);
        }
        let (Some((length, _)), false) = (last, segments.is_empty()) else {
            return Err(Error::Points);
        };
        Self::with(segments, length, false)
    }

    fn with(
        mut segments: Vec<Segment>,
        length: Duration,
        is_repeated: bool,
    ) -> Result<Self, Error> {
        segments.retain(|segment| segment.count > 0.0);
        let total: f64 = segments.iter().map(|segment| segment.count).sum();
        if !total.is_finite() {
            return Err(Error::TooMany);
        }
        Ok(Self {
            segments: segments.into(),
            total,
            length,
            is_repeated,
        })
    }

    /// The same rate all the time, in arrivals per second.
    ///
    /// # Errors
    ///
    /// If the rate is negative or not finite.
    pub fn steady(rate: f64, length: Duration) -> Result<Self, Error> {
        Self::ramp(rate, rate, length)
    }

    /// A rate that goes up or down in a straight line, in arrivals per second.
    ///
    /// # Errors
    ///
    /// If a rate is negative or not finite.
    pub fn ramp(from: f64, to: f64, length: Duration) -> Result<Self, Error> {
        Self::new([(Duration::ZERO, from), (length, to)])
    }

    /// The rates of a log, for another day like that one. It divides the length into equal parts, and
    /// counts the arrivals in each one. They can be in any order.
    ///
    /// ```
    /// # use arrivals::Profile;
    /// # use std::time::Duration;
    /// # let times = [Duration::from_secs(5)];
    /// let day = Duration::from_secs(24 * 60 * 60);
    /// let profile = Profile::from_log(times, day, 24 * 12)?; // every 5 minutes
    /// # assert_eq!(profile.length(), day);
    /// # Ok::<(), arrivals::Error>(())
    /// ```
    ///
    /// Parts that are too short also copy what was only chance that day. As a guide, use parts with 100
    /// arrivals or more.
    ///
    /// # Errors
    ///
    /// If an arrival is not before the end, or there are 0 parts.
    pub fn from_log(
        arrivals: impl IntoIterator<Item = Duration>,
        length: Duration,
        parts: u32,
    ) -> Result<Self, Error> {
        if parts == 0 {
            return Err(Error::Parts);
        }
        // Only the parts with arrivals, so many parts do not take memory.
        let mut counts = BTreeMap::new();
        for (index, at) in arrivals.into_iter().enumerate() {
            if at >= length {
                return Err(Error::Outside(index));
            }
            let part = at.as_nanos() * u128::from(parts) / length.as_nanos();
            *counts.entry(part).or_insert(0.0) += 1.0;
        }
        let start = |part: u128| nanos((part * length.as_nanos()).div_ceil(parts.into()));
        let mut points = vec![(Duration::ZERO, 0.0)];
        for (part, count) in counts {
            let (start, end) = (start(part), start(part + 1));
            let rate = count / end.saturating_sub(start).as_secs_f64();
            points.extend([(start, 0.0), (start, rate), (end, rate), (end, 0.0)]);
        }
        points.push((length, 0.0));
        Self::new(points)
    }

    /// The same profile with all the rates multiplied by a factor.
    ///
    /// # Errors
    ///
    /// If the factor is negative or not finite, or the rates become too high.
    pub fn scaled(&self, factor: f64) -> Result<Self, Error> {
        if !(factor >= 0.0 && factor.is_finite()) {
            return Err(Error::Factor);
        }
        let scale = |segment: &Segment| Segment {
            from: segment.from * factor,
            to: segment.to * factor,
            count: segment.count * factor,
            ..*segment
        };
        let segments = self.segments.iter().map(scale).collect();
        Self::with(segments, self.length, self.is_repeated)
    }

    /// Starts again each time it ends, forever.
    #[must_use]
    pub fn repeat(mut self) -> Self {
        self.is_repeated = true;
        self
    }

    /// The moment of the last point. It is the end, so no arrival is there or after.
    #[must_use]
    pub fn length(&self) -> Duration {
        self.length
    }

    /// How many arrivals there are between two moments, on average.
    #[must_use]
    pub fn expected(&self, range: Range<Duration>) -> f64 {
        let Range { start, end } = range;
        let between = |from, to| -> f64 {
            let segments = self.segments.iter();
            segments.map(|segment| segment.between(from, to)).sum()
        };
        if end <= start {
            return 0.0;
        }
        if !self.is_repeated || self.length.is_zero() {
            return between(start, end);
        }
        let length = self.length.as_nanos();
        let from = start.as_nanos() % length;
        let to = from + end.saturating_sub(start).as_nanos();
        let (times, to) = (to / length, nanos(to % length));
        if times == 0 {
            return between(nanos(from), to);
        }
        #[allow(clippy::cast_precision_loss)]
        let whole = (times - 1) as f64 * self.total;
        between(nanos(from), self.length) + whole + between(Duration::ZERO, to)
    }

    /// Random arrivals, in order. Each one is the time since the start.
    ///
    /// They are independent of each other, so any part can have more or fewer than expected. All of them
    /// are before the [`length`](Self::length), unless the profile is repeated.
    pub fn random<R: Rng>(&self, rng: R) -> Random<R> {
        Random::new(self.clone(), rng)
    }

    /// Arrivals without randomness, in order. Between any two moments there are as many as expected,
    /// rounded up or down. All of them are before the [`length`](Self::length), unless the profile is
    /// repeated.
    #[must_use]
    pub fn even(&self) -> Even {
        Even::new(self.clone())
    }
}

/// The longest duration, if there are too many.
fn nanos(nanos: u128) -> Duration {
    const SECOND: u128 = 1_000_000_000;
    let rest = u32::try_from(nanos % SECOND).unwrap_or(0);
    u64::try_from(nanos / SECOND).map_or(Duration::MAX, |seconds| Duration::new(seconds, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Due to rounding, it could go past the end, or take the root of a negative number.
    #[test]
    fn the_end_of_a_segment() {
        for nanos in (1..100_000).map(|n| n * 7_919) {
            for rates in [(3.7, 0.0), (0.0, 3.7), (0.1, 0.3), (0.3, 0.1)] {
                let end = (Duration::from_nanos(nanos), rates.1);
                let segment = Segment::new((Duration::ZERO, rates.0), end);
                let when = segment.when(segment.count);
                assert!(
                    when <= segment.length && when > segment.length * 0.999_999,
                    "{when}"
                );
            }
        }
    }
}
