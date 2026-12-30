# arrivals

[English](../README.md) · **Español** · [Português](README.pt-BR.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

Momentos de llegada al azar para pruebas de carga y simulaciones, con un ritmo que cambia: rampas, escalones,
picos y días completos.

## Cómo se usa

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

(5 por segundo, con un pico de 100 por segundo que dura 10 segundos)

Cada punto es un momento y su ritmo, en llegadas por segundo. Se unen con rectas, y dos puntos en el mismo
momento son un salto.

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

(Los ritmos de un día real, cada 5 minutos; el doble, día tras día; distinto cada vez; sin azar; cuántas hay en
promedio)

Las llegadas son iteradores de `Duration` desde el inicio, en orden. Se calculan una por una, así que un día con
millones no ocupa más memoria.

## Por qué no basta con esperar según el ritmo actual

Lo común es `sleep(-ln(u) / rate)`, con el ritmo de ese momento. Está bien si el ritmo nunca cambia. Si cambia,
una sola espera larga puede saltarse un pico completo. Aquí hay una petición cada 5 segundos, y un pico de 6
segundos con 4 por segundo ([peak.rs](../examples/peak.rs)):

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

(En el pico se esperan 24. Primero, la espera según el ritmo actual; después, esta librería: cuántas llegan en
promedio, y en cuántas corridas no llega ninguna)

Esta librería saca al azar cuántas llegadas se esperan hasta la siguiente, y luego busca el momento en que eso
pasa, con la solución exacta para una recta (E. Çinlar, *Introduction to Stochastic Processes*, 1975).

## Antes de usarla

- Solo dice cuándo: no manda peticiones ni mira el reloj.
- **Cada llegada es independiente de las otras.** El tráfico real viene más junto: la misma persona hace varias
  peticiones seguidas, o lo intenta otra vez después de un error.
- Los ritmos son por segundo. Si los tuyos son por hora, divídelos entre 3,600.
- Con `from_log`, usa partes con 100 llegadas o más. Las más cortas también copian lo que ese día fue solo azar.
- La misma semilla da las mismas llegadas, pero las últimas cifras pueden cambiar en otra plataforma.
- Si el ritmo nunca cambia, basta con [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) de
  `rand_distr`. Si tu ritmo es una función y no puntos,
  [point_process](https://crates.io/crates/point_process) la acepta, junto con su máximo.

## Cómo se prueba

- Contra las mismas llegadas calculadas con 60 cifras en Python (mpmath): 400 perfiles con ritmos de 2e-11 a 8e8,
  saltos, partes sin llegadas y pendientes casi planas. El error es cuando mucho 1 nanosegundo más 1e-15 del largo
  del perfil.
- Las esperas siguen la distribución exponencial y las cuentas la de Poisson, según
  [goodfit](https://crates.io/crates/goodfit), que nota errores de 1 %. La forma común no pasa.
- Con perfiles al azar: las llegadas están en orden, y solo donde puede haberlas. Entre dos momentos cualesquiera,
  `even` da tantas como se esperan, redondeadas hacia arriba o hacia abajo.

## Versión mínima de Rust

Rust 1.88. Depende de `rand_core`.

## Cómo contribuir

Los reportes de errores, las ideas y los pull requests son bienvenidos. Primero lee
[CONTRIBUTING.md](../CONTRIBUTING.md), y usa
[Discussions](https://github.com/fernandodilland/arrivals/discussions) para las preguntas.

## Licencia

[arrivals](https://github.com/fernandodilland/arrivals) se publica bajo la [licencia MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
