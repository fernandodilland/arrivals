# arrivals

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · **简体中文**

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

为负载测试和模拟生成随机的到达时间，速率可以变化：逐渐升降、阶梯、高峰，以及一整天的变化。

## 用法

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

（每秒 5 次，中间有一个持续 10 秒、每秒 100 次的高峰）

每个点是一个时刻及其速率，单位是每秒到达次数。各点之间用直线连接，同一时刻的两个点表示一次跳变。

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

（依次是：某一天的真实速率，每 5 分钟一个；两倍的量，日复一日；每次都不同；没有随机性；平均有多少次）

到达时间是 `Duration` 的迭代器，从起点算起，按顺序排列。它们是逐个计算的，所以即使一天有几百万次到达，也不会占用更多内存。

## 为什么不能只按当前速率等待

常见的做法是 `sleep(-ln(u) / rate)`，使用当时的速率。如果速率从不变化，这样做没有问题。如果速率会变，一次长长的等待就可能跳过整个高峰。在下面的例子中，每 5 秒有一个请求，中间有一个 6 秒的高峰，每秒 4 个（[peak.rs](../examples/peak.rs)）：

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

（高峰中预计有 24 次到达。先是按当前速率等待的做法，然后是本 crate：平均到达多少次，以及有多少比例的运行一次都没有）

本 crate 先随机抽取到下一次到达为止预计会有多少次到达，再用直线情形的精确解求出达到这个数量的时刻（E. Çinlar, *Introduction to Stochastic Processes*, 1975）。

## 使用之前

- 它只告诉你什么时候：不会发送请求，也不看时钟。
- **每次到达都与其他到达无关。** 真实的流量会更集中：同一个人会接连发出好几个请求，或者在出错后再试一次。
- 速率是按每秒算的。如果你的是按每小时算的，请除以 3,600。
- 使用 `from_log` 时，每一段应包含 100 次或更多到达。更短的时段会把那天纯属偶然的情况也照搬过来。
- 相同的种子得到相同的到达时间，但在另一个平台上，最后几位数字可能会不同。
- 如果速率从不变化，用 `rand_distr` 的 [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) 就够了。如果你的速率是一个函数而不是一些点，[point_process](https://crates.io/crates/point_process) 可以接受函数，同时需要给出它的最大值。

## 它是如何测试的

- 与用 Python（mpmath）以 60 位数字计算的同样的到达时间比较：400 条速率曲线，速率从 2e-11 到 8e8，包含跳变、没有到达的时段和几乎水平的斜率。误差最多为 1 纳秒加上整条曲线时长的 1e-15。
- 根据能察觉 1% 误差的 [goodfit](https://crates.io/crates/goodfit)，到达的间隔服从指数分布，次数服从泊松分布。常见的做法无法通过。
- 使用随机的速率曲线：到达时间按顺序排列，而且只出现在可能有到达的地方。在任意两个时刻之间，`even` 给出的次数等于预计次数向上或向下取整。

## 最低支持的 Rust 版本

Rust 1.88。它依赖 `rand_core`。

## 参与贡献

欢迎提交 bug 报告、想法和 pull request。请先阅读 [CONTRIBUTING.md](../CONTRIBUTING.md)，有问题请到 [Discussions](https://github.com/fernandodilland/arrivals/discussions) 提问。

## 许可证

[arrivals](https://github.com/fernandodilland/arrivals) 基于 [MIT 许可证](../LICENSE)发布。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland)。
