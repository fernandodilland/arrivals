# arrivals

**English** · [Español](docs/README.es.md) · [Português](docs/README.pt-BR.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

Random arrival times for load tests and simulations, with a rate that changes: ramps, steps, peaks and whole
days.

## Usage

```sh
cargo add arrivals
```

```rust
// 5 per second, with a peak of 100 per second that lasts 10 seconds.
let points = [(0, 5.0), (60, 5.0), (60, 100.0), (70, 100.0), (70, 5.0), (120, 5.0)];
let profile = Profile::new(points.map(|(at, rate)| (Duration::from_secs(at), rate)))?;

let start = Instant::now();
for at in profile.random(rand::rng()) {
    sleep_until(start + at).await;
    tokio::spawn(request());
}
```

Each point is a moment and its rate, in arrivals per second. They are joined with straight lines, and two points
at the same moment are a jump.

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

The arrivals are iterators of `Duration` since the start, in order. They are computed one by one, so a day with
millions of them does not take more memory.

## Why not just wait with the current rate

The usual way is `sleep(-ln(u) / rate)`, with the rate of that moment. It is right if the rate never changes. If
it does, a single long wait can jump over a whole peak. Here there is a request every 5 seconds, and a peak of 6
seconds with 4 per second ([peak.rs](examples/peak.rs)):

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

This crate draws how many arrivals are expected until the next one, and then finds the moment when that happens,
with the exact solution for a straight line (E. Çinlar, *Introduction to Stochastic Processes*, 1975).

## Before you use it

- It only says when: it does not send requests or look at the clock.
- **Each arrival is independent of the others.** Real traffic is more clustered: the same person makes several
  requests in a row, or tries again after an error.
- Rates are per second. If yours are per hour, divide them by 3,600.
- With `from_log`, use parts with 100 arrivals or more. Shorter ones also copy what was only chance that day.
- The same seed gives the same arrivals, but the last digits can change on another platform.
- If the rate never changes, [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) from
  `rand_distr` is enough. If your rate is a function instead of points,
  [point_process](https://crates.io/crates/point_process) accepts one, along with its maximum.

## How it is tested

- Against the same arrivals computed with 60 digits in Python (mpmath): 400 profiles with rates from 2e-11 to
  8e8, jumps, parts without arrivals and slopes that are almost flat. The error is at most 1 nanosecond plus
  1e-15 of the length of the profile.
- The gaps follow the exponential distribution and the counts the Poisson one, according to
  [goodfit](https://crates.io/crates/goodfit), which notices errors of 1%. The usual way does not pass.
- With random profiles: the arrivals are in order, and only where there can be any. Between any two moments,
  `even` gives as many as expected, rounded up or down.

## Minimum supported Rust version

Rust 1.88. It depends on `rand_core`.

## Contributing

Bug reports, ideas and pull requests are welcome. Read
[CONTRIBUTING.md](CONTRIBUTING.md) first, and use
[Discussions](https://github.com/fernandodilland/arrivals/discussions) for questions.

## License

[arrivals](https://github.com/fernandodilland/arrivals) is released under the [MIT license](LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
