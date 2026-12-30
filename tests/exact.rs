//! Against the same arrivals computed with 60 digits in Python (mpmath): 400 profiles with rates from
//! 1e-11 to 1e8 per second, jumps, parts without arrivals, and slopes that are almost flat.

#![allow(clippy::cast_precision_loss)]

use std::time::Duration;

use arrivals::Profile;

/// The points, when each arrival is, and how many there are between two moments.
type Case = (Vec<(Duration, f64)>, Vec<u64>, (u64, u64, f64));

fn cases() -> Vec<Case> {
    let nanos = |text: &str| text.parse::<u64>().unwrap();
    let point = |text: &str| {
        let (at, rate) = text.split_once(':').unwrap();
        (Duration::from_nanos(nanos(at)), rate.parse().unwrap())
    };
    let case = |line: &str| {
        let parts: Vec<_> = line.split('|').collect();
        let range: Vec<_> = parts[2].split(' ').collect();
        (
            parts[0].split(' ').map(point).collect(),
            parts[1].split(' ').map(nanos).collect(),
            (nanos(range[0]), nanos(range[1]), range[2].parse().unwrap()),
        )
    };
    let cases: Vec<_> = include_str!("data/exact.txt").lines().map(case).collect();
    assert_eq!(cases.len(), 400);
    cases
}

#[test]
fn each_arrival() {
    for (points, expected, _) in cases() {
        let profile = Profile::new(points).unwrap();
        let found: Vec<_> = profile.even().map(|at| at.as_nanos()).collect();
        assert_eq!(found.len(), expected.len());
        let length = profile.length().as_nanos() as f64;
        for (found, expected) in found.into_iter().zip(expected) {
            let error = found.abs_diff(expected.into()) as f64;
            assert!(error <= 1.0 + 1e-15 * length, "{error} of {length}");
        }
    }
}

#[test]
fn how_many() {
    for (points, _, (from, to, expected)) in cases() {
        let profile = Profile::new(points).unwrap();
        let range = Duration::from_nanos(from)..Duration::from_nanos(to);
        let found = profile.expected(range);
        assert!(
            (found - expected).abs() <= 1e-12 * expected,
            "{found} {expected}"
        );
    }
}
