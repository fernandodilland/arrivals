//! A service gets a request every 5 seconds, except in a peak of 6 seconds with 4 per second. That is
//! 24 in the peak. The usual way is to wait with the current rate, and that can jump over the peak.
//!
//! `cargo run --example peak`

use std::time::Duration;

use arrivals::{Error, Profile};
use rand::rngs::SmallRng;
use rand::{RngExt, SeedableRng};

const RUNS: u32 = 10_000;
const PEAK: std::ops::Range<Duration> = Duration::from_secs(60)..Duration::from_secs(66);

fn usual(rng: &mut SmallRng) -> Vec<Duration> {
    let mut arrivals = Vec::new();
    let mut at = Duration::ZERO;
    while at < Duration::from_secs(120) {
        let rate = if PEAK.contains(&at) { 4.0 } else { 0.2 };
        let wait = -(1.0 - rng.random::<f64>()).ln() / rate;
        at += Duration::from_secs_f64(wait);
        arrivals.push(at);
    }
    arrivals
}

fn main() -> Result<(), Error> {
    let points = [
        (0, 0.2),
        (60, 0.2),
        (60, 4.0),
        (66, 4.0),
        (66, 0.2),
        (120, 0.2),
    ];
    let profile = Profile::new(points.map(|(at, rate)| (Duration::from_secs(at), rate)))?;
    let mut rng = SmallRng::seed_from_u64(1);

    println!("expected in the peak: {:.0}", profile.expected(PEAK));
    let mut show = |name: &str, run: &mut dyn FnMut(&mut SmallRng) -> Vec<Duration>| {
        let (mut all, mut none) = (0, 0);
        for _ in 0..RUNS {
            let arrivals = run(&mut rng);
            let count = arrivals.iter().filter(|at| PEAK.contains(at)).count();
            all += count;
            none += u32::from(count == 0);
        }
        #[allow(clippy::cast_precision_loss)]
        let average = all as f64 / f64::from(RUNS);
        let none = 100.0 * f64::from(none) / f64::from(RUNS);
        println!("{name:22} {average:4.1} on average, and none in {none:.0}% of the runs");
    };
    show("waiting with the rate:", &mut usual);
    show("arrivals:", &mut |rng| profile.random(rng).collect());
    Ok(())
}
