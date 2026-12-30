# arrivals

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · [Français](README.fr.md) · **Deutsch** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

Zufällige Ankunftszeiten für Lasttests und Simulationen, mit einer Rate, die sich ändert: Rampen, Stufen,
Spitzen und ganze Tage.

## Verwendung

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

(5 pro Sekunde, mit einer Spitze von 100 pro Sekunde, die 10 Sekunden dauert)

Jeder Punkt ist ein Zeitpunkt und seine Rate, in Ankünften pro Sekunde. Sie werden mit geraden Linien
verbunden, und zwei Punkte zum selben Zeitpunkt sind ein Sprung.

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

(Die Raten eines echten Tages, alle 5 Minuten; doppelt so viele, Tag für Tag; jedes Mal anders; ohne Zufall;
wie viele es im Schnitt sind)

Die Ankünfte sind Iteratoren von `Duration` seit dem Start, der Reihe nach. Sie werden einzeln berechnet, ein
Tag mit Millionen davon braucht also nicht mehr Speicher.

## Warum nicht einfach mit der aktuellen Rate warten

Der übliche Weg ist `sleep(-ln(u) / rate)`, mit der Rate in diesem Moment. Das ist richtig, wenn sich die Rate
nie ändert. Ändert sie sich, kann eine einzige lange Wartezeit eine ganze Spitze überspringen. Hier gibt es
alle 5 Sekunden eine Anfrage und eine Spitze von 6 Sekunden mit 4 pro Sekunde
([peak.rs](../examples/peak.rs)):

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

(In der Spitze werden 24 erwartet. Zuerst das Warten mit der aktuellen Rate, dann dieses Crate: wie viele im
Schnitt ankommen und in wie vielen Durchläufen gar keine)

Dieses Crate zieht zufällig, wie viele Ankünfte bis zur nächsten erwartet werden, und sucht dann den
Zeitpunkt, an dem das eintritt, mit der exakten Lösung für eine gerade Linie (E. Çinlar, *Introduction to
Stochastic Processes*, 1975).

## Bevor du es verwendest

- Es sagt nur, wann: Es schickt keine Anfragen und schaut nicht auf die Uhr.
- **Jede Ankunft ist unabhängig von den anderen.** Echter Traffic kommt geballter: Dieselbe Person stellt
  mehrere Anfragen hintereinander oder versucht es nach einem Fehler noch einmal.
- Die Raten gelten pro Sekunde. Sind deine pro Stunde, teile sie durch 3.600.
- Nimm bei `from_log` Abschnitte mit 100 Ankünften oder mehr. Kürzere übernehmen auch, was an diesem Tag nur
  Zufall war.
- Derselbe Seed ergibt dieselben Ankünfte, aber auf einer anderen Plattform können die letzten Stellen
  abweichen.
- Ändert sich die Rate nie, reicht [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) aus
  `rand_distr`. Hast du für die Rate eine Funktion statt Punkten, nimmt
  [point_process](https://crates.io/crates/point_process) sie an, zusammen mit ihrem Maximum.

## Wie es getestet wird

- Gegen dieselben Ankünfte, mit 60 Stellen in Python (mpmath) berechnet: 400 Profile mit Raten von 2e-11 bis
  8e8, Sprüngen, Abschnitten ohne Ankünfte und fast flachen Steigungen. Der Fehler beträgt höchstens 1
  Nanosekunde plus 1e-15 der Länge des Profils.
- Die Abstände folgen der Exponentialverteilung und die Anzahlen der Poisson-Verteilung, laut
  [goodfit](https://crates.io/crates/goodfit), das Fehler von 1 % bemerkt. Der übliche Weg besteht den Test
  nicht.
- Mit zufälligen Profilen: Die Ankünfte sind in der richtigen Reihenfolge und nur dort, wo es welche geben
  kann. Zwischen zwei beliebigen Zeitpunkten liefert `even` so viele, wie erwartet werden, auf- oder
  abgerundet.

## Minimal unterstützte Rust-Version

Rust 1.88. Es hängt von `rand_core` ab.

## Mitwirken

Fehlerberichte, Ideen und Pull Requests sind willkommen. Lies zuerst [CONTRIBUTING.md](../CONTRIBUTING.md) und
nutze die [Discussions](https://github.com/fernandodilland/arrivals/discussions) für Fragen.

## Lizenz

[arrivals](https://github.com/fernandodilland/arrivals) wird unter der [MIT-Lizenz](../LICENSE) veröffentlicht.
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
