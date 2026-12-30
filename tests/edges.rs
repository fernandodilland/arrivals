//! Profiles that are strange, wrong or very large.

use std::convert::Infallible;
use std::time::Duration;

use arrivals::{Error, Profile};
use proptest::prelude::*;
use rand::rngs::SmallRng;
use rand::{SeedableRng, TryRng};

fn seconds(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

fn rng() -> SmallRng {
    SmallRng::seed_from_u64(1)
}

#[test]
fn errors() {
    let new =
        |points: &[(u64, f64)]| Profile::new(points.iter().map(|&(at, rate)| (seconds(at), rate)));
    assert_eq!(new(&[]), Err(Error::Points));
    assert_eq!(new(&[(3, 1.0)]), Err(Error::Points));
    assert_eq!(new(&[(0, 1.0), (5, 1.0), (4, 1.0)]), Err(Error::Order(2)));
    for rate in [-1.0, -f64::MIN_POSITIVE, f64::NAN, f64::INFINITY] {
        assert_eq!(new(&[(0, 1.0), (5, rate)]), Err(Error::Rate(1)));
        assert_eq!(Profile::steady(rate, seconds(1)), Err(Error::Rate(0)));
        let steady = Profile::steady(1.0, seconds(1)).unwrap();
        assert_eq!(steady.scaled(rate), Err(Error::Factor));
    }
    assert_eq!(new(&[(0, f64::MAX), (5, f64::MAX)]), Err(Error::TooMany));
    let steady = Profile::steady(1e300, seconds(1)).unwrap();
    assert_eq!(steady.scaled(1e300), Err(Error::TooMany));
    let log = |length, parts| Profile::from_log([seconds(1), seconds(5)], length, parts);
    assert_eq!(log(seconds(5), 3), Err(Error::Outside(1)));
    assert_eq!(log(Duration::ZERO, 3), Err(Error::Outside(0)));
    assert_eq!(log(seconds(6), 0), Err(Error::Parts));
    assert_eq!(
        Error::Order(2).to_string(),
        "point 2 is before the previous one"
    );
}

/// Without arrivals it ends, also if it is repeated.
#[test]
fn nothing() {
    for profile in [
        Profile::steady(0.0, seconds(10)),
        Profile::steady(5.0, Duration::ZERO),
        Profile::new([(seconds(3), 1.0), (seconds(3), 9.0)]),
        Profile::steady(5.0, seconds(1)).and_then(|profile| profile.scaled(0.0)),
    ] {
        let profile = profile.unwrap();
        for profile in [profile.clone(), profile.repeat()] {
            assert_eq!(profile.even().next(), None);
            assert_eq!(profile.random(rng()).next(), None);
            assert_eq!(profile.expected(Duration::ZERO..Duration::MAX), 0.0);
        }
    }
}

#[test]
fn even() {
    let millis = |profile: Profile, count| -> Vec<_> {
        profile
            .even()
            .take(count)
            .map(|at| at.as_millis())
            .collect()
    };
    let steady = Profile::steady(4.0, seconds(1)).unwrap();
    assert_eq!(millis(steady.clone(), 9), [125, 375, 625, 875]);
    assert_eq!(millis(steady.repeat(), 6), [125, 375, 625, 875, 1125, 1375]);
    // The end is not part of it.
    let half = Profile::steady(0.5, seconds(1)).unwrap();
    assert_eq!(millis(half.clone(), 9), []);
    assert_eq!(millis(half.repeat(), 3), [1_000, 3_000, 5_000]);
    // The middle has none, and it starts late.
    let points = [
        (10, 1.0),
        (12, 1.0),
        (12, 0.0),
        (20, 0.0),
        (20, 1.0),
        (21, 1.0),
    ];
    let holes = Profile::new(points.map(|(at, rate)| (seconds(at), rate))).unwrap();
    assert_eq!(millis(holes.clone(), 9), [10_500, 11_500, 20_500]);
    assert_eq!(millis(holes.repeat(), 4), [10_500, 11_500, 20_500, 31_500]);
}

#[test]
fn scaled() {
    let ramp = |from, to| Profile::ramp(from, to, seconds(10)).unwrap();
    assert_eq!(ramp(1.0, 3.0).scaled(2.0), Ok(ramp(2.0, 6.0)));
    assert_eq!(
        ramp(1.0, 3.0).repeat().scaled(2.0),
        Ok(ramp(2.0, 6.0).repeat())
    );
}

#[test]
fn it_repeats() {
    let day = Profile::ramp(0.0, 2.0, seconds(10)).unwrap().repeat();
    assert_eq!(day.length(), seconds(10));
    for (from, to, expected) in [
        (0, 10, 10.0),
        (0, 5, 2.5),
        (5, 15, 10.0),
        (12, 13, 0.5),
        (3, 1_000_003, 1e6),
        (7, 7, 0.0),
        (9, 2, 0.0),
    ] {
        let found = day.expected(seconds(from)..seconds(to));
        assert!((found - expected).abs() < 1e-9, "{from} {to} {found}");
    }
    let late = day.even().nth(1_000_000 - 1).unwrap();
    let first = day.even().nth(9).unwrap();
    let other = first + seconds(999_990);
    assert!(late.abs_diff(other) < Duration::from_nanos(100));
    let count = day
        .random(rng())
        .take_while(|at| *at < seconds(100_000))
        .count();
    assert!(count.abs_diff(100_000) < 2_000, "{count}");
}

/// `0.4 / 0.1` is rounded to 4, and the remainder is almost 0.1. Together they are one repeat too many.
#[test]
fn each_one_in_its_repeat() {
    for each in [3, 7, 10, 30, 49, 100, 1_000, 86_400] {
        let rate = 1.0 / f64::from(each);
        for length in [1, 2, 3] {
            let profile = Profile::steady(rate, seconds(length)).unwrap().repeat();
            for (index, at) in (0..500).zip(profile.even()) {
                let expected = (f64::from(index) + 0.5) * f64::from(each);
                let error = (at.as_secs_f64() - expected).abs();
                assert!(error < 1e-6 * expected, "{each} {length} {index} {at:?}");
            }
        }
    }
}

/// A microsecond at the end of a year has no fewer digits than one at the start.
#[test]
fn a_short_part_far_away() {
    let year = Profile::steady(1_000.0, seconds(365 * 86_400)).unwrap();
    let from = seconds(364 * 86_400);
    let found = year.expected(from..from + Duration::from_micros(1));
    assert!((found - 1e-3).abs() < 1e-15, "{found}");
}

/// It does not go through the repeats one by one if most of them have no arrivals.
#[test]
fn few_arrivals_in_many_repeats() {
    let rare = Profile::steady(1e-12, seconds(1)).unwrap().repeat();
    let first = rare.even().next().unwrap().as_secs_f64();
    assert!((first / 0.5e12 - 1.0).abs() < 1e-9, "{first}");
    let average = rare.random(rng()).take(1_000).last().unwrap().as_secs_f64() / 1e15;
    assert!((average - 1.0).abs() < 0.2, "{average}");
    // When a `Duration` cannot be longer, it ends.
    let never = Profile::steady(1e-300, seconds(1)).unwrap().repeat();
    let mut arrivals = never.even();
    assert_eq!((arrivals.next(), arrivals.next()), (None, None));
    let last = Profile::steady(1e-18, seconds(3)).unwrap().repeat();
    let mut arrivals = last.even();
    assert_eq!(arrivals.by_ref().count(), 18);
    assert_eq!(arrivals.next(), None);
}

/// The same with random ones: after the end, one that is close could still be in time.
#[test]
fn after_the_end_there_are_no_more() {
    let last = Profile::steady(1e-18, seconds(3)).unwrap().repeat();
    let mut arrivals = last.random(rng());
    assert!(arrivals.by_ref().count() > 5);
    assert_eq!(arrivals.take(1_000).count(), 0);
}

/// Random numbers that are chosen.
struct Chosen<I>(I);

impl<I: Iterator<Item = u64>> TryRng for Chosen<I> {
    type Error = Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Infallible> {
        unreachable!("it uses numbers of 64 bits")
    }

    fn try_next_u64(&mut self) -> Result<u64, Infallible> {
        Ok(self.0.next().unwrap())
    }

    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Infallible> {
        unreachable!("it uses numbers of 64 bits")
    }
}

/// The smallest and the largest random number.
#[test]
fn the_ends_of_chance() {
    for from in [0.0, 2.0] {
        let profile = Profile::ramp(from, 1.0, seconds(200)).unwrap();
        let arrivals = profile.random(Chosen(std::iter::repeat(0)));
        assert_eq!(arrivals.take(3).collect::<Vec<_>>(), [Duration::ZERO; 3]);
    }
    // The longest wait is of 53 ln 2 arrivals.
    let profile = Profile::steady(1.0, seconds(100)).unwrap();
    let arrivals = profile.random(Chosen(std::iter::repeat(u64::MAX)));
    let arrivals: Vec<_> = arrivals.map(|at| at.as_micros()).collect();
    assert_eq!(arrivals, [36_736_800, 73_473_601]);
}

/// Arrivals that are almost together, after so many years that an `f64` cannot tell them apart. Due to
/// rounding, the second one could be before the first.
#[test]
fn the_order_in_a_long_profile() {
    let profile = Profile::ramp(0.0, 1.5e-8, seconds(5_000_000_000)).unwrap();
    for first in (1..500).map(|n| u64::MAX - (n << 34)) {
        let numbers = std::iter::once(first).chain(std::iter::repeat(1 << 15));
        let arrivals: Vec<_> = profile.random(Chosen(numbers)).take(20).collect();
        assert!(arrivals.is_sorted(), "{arrivals:?}");
    }
}

#[test]
fn very_large_and_very_small() {
    let long = Profile::steady(1e-18, Duration::MAX).unwrap();
    assert_eq!(long.even().count(), 18);
    assert!(long.random(rng()).count() < 60);
    let points = [
        (Duration::ZERO, 1e-19),
        (Duration::MAX, 1e-18),
        (Duration::MAX, 5.0),
    ];
    assert_eq!(Profile::new(points).unwrap().even().count(), 10);
    let fast = Profile::steady(1e300, seconds(1)).unwrap();
    assert!(fast.random(rng()).take(1_000).all(|at| at <= seconds(1)));
    let tiny = Profile::steady(f64::MIN_POSITIVE, Duration::from_nanos(1)).unwrap();
    assert_eq!(tiny.random(rng()).next(), None);
    let short = Profile::ramp(0.0, 4e9, Duration::from_nanos(1)).unwrap();
    assert_eq!(short.even().count(), 2);
}

#[test]
fn a_log() {
    let log = [7, 1, 0, 2, 65, 61].map(seconds);
    let profile = Profile::from_log(log, seconds(100), 10).unwrap();
    // The end without arrivals is also part of the day.
    assert_eq!(profile.length(), seconds(100));
    for (from, to, expected) in [
        (0, 10, 4.0),
        (10, 60, 0.0),
        (60, 70, 2.0),
        (0, 5, 2.0),
        (70, 100, 0.0),
    ] {
        let found = profile.expected(seconds(from)..seconds(to));
        assert!((found - expected).abs() < 1e-12, "{from} {to} {found}");
    }
    assert_eq!(profile.scaled(10.0).unwrap().even().count(), 60);

    // Without arrivals it is a day without arrivals, and the parts do not take memory.
    let empty = Profile::from_log([], seconds(100), u32::MAX).unwrap();
    assert_eq!((empty.length(), empty.even().next()), (seconds(100), None));
    let ends = [
        Duration::ZERO,
        Duration::MAX.saturating_sub(Duration::from_nanos(1)),
    ];
    let longest = Profile::from_log(ends, Duration::MAX, u32::MAX).unwrap();
    assert_eq!(longest.even().count(), 2);
}

fn profiles() -> impl Strategy<Value = Vec<(Duration, f64)>> {
    let rate = prop_oneof![Just(0.0), 0.0..5.0, 0.0..500.0];
    let step = prop_oneof![Just(0), 0..5_000_000_000u64];
    proptest::collection::vec((step, rate), 2..9).prop_map(|steps| {
        let mut at = Duration::ZERO;
        let mut points = Vec::new();
        for (step, rate) in steps {
            at += Duration::from_nanos(step);
            points.push((at, rate));
        }
        points
    })
}

proptest! {
    /// Between any two moments there are as many as expected, rounded up or down.
    #[test]
    fn even_in_any_part(points in profiles(), from in 0..30_000u64, to in 0..30_000u64, is_repeated: bool) {
        let mut profile = Profile::new(points).unwrap();
        if is_repeated {
            profile = profile.repeat();
        }
        let part = Duration::from_millis(from)..Duration::from_millis(to);
        let arrivals = profile.even().take_while(|at| *at < part.end);
        let count = arrivals.filter(|at| part.contains(at)).count();
        let expected = profile.expected(part);
        #[allow(clippy::cast_precision_loss)]
        let count = count as f64;
        prop_assert!((count - expected).abs() < 1.0 + 1e-6, "{} {}", count, expected);
    }

    /// They are in order, and only where there can be some.
    #[test]
    fn random_ones(points in profiles(), seed: u64) {
        let profile = Profile::new(points.clone()).unwrap();
        let arrivals: Vec<_> = profile.random(SmallRng::seed_from_u64(seed)).collect();
        prop_assert!(arrivals.is_sorted());
        for at in arrivals {
            let here = |pair: &[(Duration, f64)]| {
                pair[0].0 <= at && at < pair[1].0 && pair[0].0 < pair[1].0 && pair[0].1 + pair[1].1 > 0.0
            };
            prop_assert!(points.windows(2).any(here), "{:?}", at);
        }
    }

    /// The parts add up.
    #[test]
    fn expected_adds_up(points in profiles(), mut cuts in [0..60_000u64, 0..60_000, 0..60_000], is_repeated: bool) {
        let mut profile = Profile::new(points).unwrap();
        if is_repeated {
            profile = profile.repeat();
        }
        cuts.sort_unstable();
        let [a, b, c] = cuts.map(Duration::from_millis);
        let sum = profile.expected(a..b) + profile.expected(b..c);
        let all = profile.expected(a..c);
        prop_assert!((sum - all).abs() <= 1e-9 * (1.0 + all), "{} {}", sum, all);
    }

    /// Each arrival is counted in its part, also if the parts are not a whole number of nanoseconds.
    #[test]
    fn parts_of_a_log(log in proptest::collection::vec(0..1_000u64, 0..30), more in 1..50u64, parts in 1..2_000u32) {
        let length = log.iter().max().unwrap_or(&0) + more;
        let nanos = Duration::from_nanos;
        let profile = Profile::from_log(log.iter().copied().map(nanos), nanos(length), parts).unwrap();
        prop_assert_eq!(profile.length(), nanos(length));
        let part = |at: u64| at * u64::from(parts) / length;
        let mut from = 0;
        for to in 1..=length {
            if to == length || part(to) != part(from) {
                let count = log.iter().filter(|at| (from..to).contains(at)).count();
                let found = profile.expected(nanos(from)..nanos(to));
                #[allow(clippy::cast_precision_loss)]
                let count = count as f64;
                prop_assert!((found - count).abs() < 1e-9, "{}..{} {} {}", from, to, found, count);
                from = to;
            }
        }
    }
}

/// The end is not part of the profile, and rounding must not take an arrival there.
#[test]
fn the_end_is_not_part_of_it() {
    let length = Duration::from_millis(1);
    let points = [
        (Duration::ZERO, 1e8),
        (length, 1e8),
        (length, 0.0),
        (length * 2, 0.0),
    ];
    let profile = Profile::new(points).unwrap();
    let mut rng = rng();
    for _ in 0..300 {
        assert!(profile.random(&mut rng).last().unwrap() < length);
    }
}
