//! The arrivals have the right distribution. The checks of `goodfit` fail by chance once in a billion
//! runs, and notice errors of 1%.

use std::time::Duration;

use arrivals::Profile;
use goodfit::Check;
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};

fn seconds(seconds: f64) -> Duration {
    Duration::from_secs_f64(seconds)
}

/// It has jumps, ramps up and down, and a part without arrivals.
const POINTS: [(f64, f64); 9] = [
    (0.0, 0.5),
    (3.0, 0.5),
    (3.0, 9.0),
    (4.0, 9.0),
    (4.0, 1.0),
    (5.0, 0.0),
    (7.0, 0.0),
    (9.0, 2.0),
    (10.0, 0.1),
];

fn profile() -> Profile {
    Profile::new(POINTS.map(|(at, rate)| (seconds(at), rate))).unwrap()
}

fn rate(at: f64) -> f64 {
    let after = POINTS.iter().position(|point| point.0 > at).unwrap();
    let ((x, from), (y, to)) = (POINTS[after - 1], POINTS[after]);
    from + (to - from) * (at - x) / (y - x)
}

/// How many arrivals were expected between one and the next: for any profile, it follows an
/// exponential distribution with a mean of 1.
fn check_gaps(
    profile: &Profile,
    mut arrivals: impl Iterator<Item = Duration>,
) -> Result<(), goodfit::Error> {
    let mut last = Duration::ZERO;
    let gap = || {
        let start = std::mem::replace(&mut last, arrivals.next().unwrap());
        profile.expected(start..last)
    };
    Check::new(gap).cdf(|gap| 1.0 - (-gap).exp()).map(drop)
}

#[test]
fn the_gaps() {
    let days = profile().repeat();
    check_gaps(&days, days.random(rand::rng())).unwrap();

    // Any other profile.
    let mut rng = SmallRng::seed_from_u64(1);
    for _ in 0..8 {
        let mut at = 0.0;
        let points = (0..rng.random_range(2..9)).map(|_| {
            at += rng.random_range(0.0..3.0) * f64::from(rng.random_range(0..3));
            (
                seconds(at),
                rng.random_range(0.0..5.0) * f64::from(rng.random_range(0..3)),
            )
        });
        let points: Vec<_> = points.collect();
        let days = Profile::new(points).unwrap().repeat();
        if days.even().next().is_some() {
            check_gaps(&days, days.random(rand::rng())).unwrap();
        }
    }
}

/// The usual way, which is to wait with the current rate, does not pass the same check.
#[test]
fn the_usual_way_is_wrong() {
    let days = profile().repeat();
    let mut rng = rand::rng();
    let mut at = 0.0;
    let usual = std::iter::from_fn(|| {
        // With a rate of 0 it would wait forever.
        at += -(1.0 - rng.random::<f64>()).ln() / rate(at % 10.0).max(0.1);
        Some(seconds(at))
    });
    assert!(check_gaps(&days, usual).is_err());
}

/// The probability of this many, if there are `mean` on average.
fn poisson(mean: f64, count: u32) -> f64 {
    (1..=count).map(|n| mean / f64::from(n)).product::<f64>() * (-mean).exp()
}

/// The count in each part follows a Poisson distribution, and is independent of the others.
#[test]
fn the_counts() {
    let profile = profile();
    let mut rng = rand::rng();
    let mut count = |parts: [(f64, f64); 2]| {
        let arrivals: Vec<_> = profile.random(&mut rng).collect();
        parts.map(|(from, to)| {
            let part = seconds(from)..seconds(to);
            u32::try_from(arrivals.iter().filter(|at| part.contains(at)).count()).unwrap()
        })
    };
    // There are 9 in the jump, and 3.05 at the end. The ones that almost never happen go together.
    let (first, second) = ((3.0, 4.0), (7.0, 10.0));
    let expected = |mean, most| {
        let each = (0..most).map(move |n| (n, poisson(mean, n)));
        let rest = 1.0 - each.clone().map(|(_, chance)| chance).sum::<f64>();
        each.chain([(most, rest)])
    };
    Check::new(|| count([first, second])[0].min(18))
        .frequencies(expected(9.0, 18))
        .unwrap();
    Check::new(|| count([first, second])[1].min(9))
        .frequencies(expected(3.05, 9))
        .unwrap();
    let few = |mean, most| (0..=most).map(|n| poisson(mean, n)).sum::<f64>();
    Check::new(|| count([first, second]))
        .probability(few(9.0, 8) * few(3.05, 2), |[a, b]| *a <= 8 && *b <= 2)
        .unwrap();
}

#[test]
fn the_same_seed_is_the_same() {
    let arrivals = |seed| -> Vec<_> { profile().random(SmallRng::seed_from_u64(seed)).collect() };
    assert_eq!(arrivals(1), arrivals(1));
    assert_ne!(arrivals(1), arrivals(2));
}
