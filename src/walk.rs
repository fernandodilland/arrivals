use std::iter::FusedIterator;
use std::time::Duration;

use rand_core::Rng;

use crate::Profile;

/// Goes through a profile by the number of expected arrivals.
#[derive(Debug, Clone)]
struct Walk {
    profile: Profile,
    /// When the current repeat started.
    start: Duration,
    /// The current segment, and how many arrivals were expected in it until now.
    segment: usize,
    count: f64,
    last: Duration,
    is_over: bool,
}

impl Walk {
    fn new(profile: Profile) -> Self {
        Self {
            profile,
            start: Duration::ZERO,
            segment: 0,
            count: 0.0,
            last: Duration::ZERO,
            is_over: false,
        }
    }

    /// The moment when this many more arrivals are expected.
    fn next(&mut self, more: f64) -> Option<Duration> {
        if self.is_over {
            return None;
        }
        let at = self.find(self.count + more);
        self.is_over = at.is_none();
        // If they are almost together, rounding can put this one before the previous one.
        self.last = self.last.max(at?);
        Some(self.last)
    }

    fn find(&mut self, mut count: f64) -> Option<Duration> {
        loop {
            let Some(segment) = self.profile.segments.get(self.segment) else {
                if !self.profile.is_repeated {
                    return None;
                }
                // If arrivals are rare, many repeats can go by without one. If there are none, this is
                // not a number, and it ends. The remainder is exact, and the quotient is not: to take
                // its floor could be one repeat too many.
                let rest = count % self.profile.total;
                let times = ((count - rest) / self.profile.total).round();
                let skipped = self.profile.length.as_secs_f64() * times;
                let skipped = Duration::try_from_secs_f64(skipped).ok()?;
                self.start = self.start.checked_add(self.profile.length)?;
                self.start = self.start.checked_add(skipped)?;
                count = rest;
                self.segment = 0;
                continue;
            };
            if count < segment.count {
                self.count = count;
                let at = Duration::try_from_secs_f64(segment.when(count)).ok()?;
                // Rounding can take it to the end, which is not part of the segment.
                let last = segment.end.saturating_sub(Duration::from_nanos(1));
                let at = segment.start.saturating_add(at).min(last);
                return self.start.checked_add(at);
            }
            count -= segment.count;
            self.segment += 1;
        }
    }
}

/// Random arrivals, from [`Profile::random`].
#[derive(Debug, Clone)]
pub struct Random<R> {
    walk: Walk,
    rng: R,
}

impl<R: Rng> Random<R> {
    pub(crate) fn new(profile: Profile, rng: R) -> Self {
        let walk = Walk::new(profile);
        Self { walk, rng }
    }
}

impl<R: Rng> Iterator for Random<R> {
    type Item = Duration;

    fn next(&mut self) -> Option<Duration> {
        // From 0 to 1, without the 1. It has 53 bits, so it is exact.
        #[allow(clippy::cast_precision_loss)]
        let unit = (self.rng.next_u64() >> 11) as f64 / (1_u64 << 53) as f64;
        self.walk.next(-(-unit).ln_1p())
    }
}

impl<R: Rng> FusedIterator for Random<R> {}

/// Evenly spaced arrivals, from [`Profile::even`].
#[derive(Debug, Clone)]
pub struct Even {
    walk: Walk,
    more: f64,
}

impl Even {
    pub(crate) fn new(profile: Profile) -> Self {
        let walk = Walk::new(profile);
        Self { walk, more: 0.5 }
    }
}

impl Iterator for Even {
    type Item = Duration;

    fn next(&mut self) -> Option<Duration> {
        let more = std::mem::replace(&mut self.more, 1.0);
        self.walk.next(more)
    }
}

impl FusedIterator for Even {}
