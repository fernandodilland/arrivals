# arrivals

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **日本語** · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

負荷テストやシミュレーションのために、ランダムな到着時刻を作ります。レートは変化させることができ、緩やかな増減、段階的な変化、ピーク、丸一日の変化を表せます。

## 使い方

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

（毎秒 5 件で、途中に毎秒 100 件のピークが 10 秒間あります）

それぞれの点は、ある時点と、そのときのレート（毎秒の到着数）です。点と点は直線で結ばれます。同じ時点に点が二つあれば、レートはそこで一気に変わります。

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

（上から順に、実際の一日のレートを 5 分ごとに求める、2 倍にして毎日繰り返す、毎回異なる到着、ランダムではない到着、平均で何件あるか、です）

到着は、開始からの時間を表す `Duration` のイテレーターで、順番に並んでいます。一つずつ計算するので、一日に何百万件あっても、メモリの使用量は増えません。

## 今のレートに合わせて待つだけでは足りない理由

よくある方法は、その時点のレートを使った `sleep(-ln(u) / rate)` です。レートがまったく変わらなければ、これで問題ありません。しかしレートが変わると、一度の長い待ち時間がピークを丸ごと飛び越えてしまうことがあります。次の例では、リクエストは 5 秒に一件で、途中に毎秒 4 件のピークが 6 秒間あります（[peak.rs](../examples/peak.rs)）。

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

（ピークで見込まれるのは 24 件です。一つ目は今のレートに合わせて待つ方法、二つ目はこのクレートで、平均の件数と、一件も来なかった実行の割合を示しています）

このクレートは、次の到着までに見込まれる到着の数をランダムに決め、それに達する時点を、直線に対する厳密な解で求めます（E. Çinlar, *Introduction to Stochastic Processes*, 1975）。

## 使う前に

- 分かるのは「いつ」だけです。リクエストは送らず、時計も見ません。
- **到着は、一つ一つがほかの到着から独立しています。** 実際のトラフィックはもっと固まって届きます。同じ人が続けて何度かリクエストを送ったり、エラーの後にもう一度試したりするからです。
- レートは毎秒の値です。毎時の値なら、3,600 で割ってください。
- `from_log` では、一つの区間に到着が 100 件以上入るようにしてください。それより短い区間では、その日たまたま起きただけのことまで写し取ってしまいます。
- 同じシードからは同じ到着が得られますが、別のプラットフォームでは末尾の桁が変わることがあります。
- レートがまったく変わらないなら、`rand_distr` の [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) で十分です。レートが点ではなく関数で表されているなら、[point_process](https://crates.io/crates/point_process) が、関数とその最大値を受け取ります。

## テスト方法

- Python（mpmath）を使って 60 桁で計算した同じ到着と比べます。2e-11～8e8 のレート、急な変化、到着のない部分、ほとんど平らな傾きを含む 400 個のプロファイルです。誤差は最大でも、1 ナノ秒にプロファイルの長さの 1e-15 を足した値です。
- 到着の間隔が指数分布に、件数がポアソン分布に従うことを、1% の誤りにも気づく [goodfit](https://crates.io/crates/goodfit) で確認します。よくある方法は合格しません。
- ランダムなプロファイルで、到着が順番どおりに並び、到着がありうるところにだけあることを確認します。どの二つの時点の間でも、`even` が返す到着の数は、見込まれる数を切り上げるか切り捨てたものになります。

## サポートする最小の Rust バージョン

Rust 1.88 です。`rand_core` に依存します。

## コントリビューション

バグ報告、アイデア、プルリクエストを歓迎します。まず [CONTRIBUTING.md](../CONTRIBUTING.md) をお読みください。質問には [Discussions](https://github.com/fernandodilland/arrivals/discussions) をご利用ください。

## ライセンス

[arrivals](https://github.com/fernandodilland/arrivals) は [MIT ライセンス](../LICENSE)の下で公開されています。Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
