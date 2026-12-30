# arrivals

[English](../README.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

Momentos de chegada aleatórios para testes de carga e simulações, com um ritmo que muda: rampas, degraus, picos
e dias inteiros.

## Uso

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

(5 por segundo, com um pico de 100 por segundo que dura 10 segundos)

Cada ponto é um momento e o seu ritmo, em chegadas por segundo. Eles são unidos por retas, e dois pontos no
mesmo momento são um salto.

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

(Os ritmos de um dia real, a cada 5 minutos; o dobro, dia após dia; diferente a cada vez; sem nada aleatório;
quantas há, em média)

As chegadas são iteradores de `Duration` desde o início, em ordem. São calculadas uma por uma, então um dia com
milhões delas não ocupa mais memória.

## Por que não basta esperar de acordo com o ritmo atual

O comum é `sleep(-ln(u) / rate)`, com o ritmo daquele momento. Isso está certo se o ritmo nunca muda. Se ele
muda, uma única espera longa pode pular um pico inteiro. Aqui há uma requisição a cada 5 segundos, e um pico de
6 segundos com 4 por segundo ([peak.rs](../examples/peak.rs)):

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

(No pico são esperadas 24. Primeiro, a espera de acordo com o ritmo atual; depois, este crate: quantas chegam em
média, e em quantas execuções não chega nenhuma)

Este crate sorteia quantas chegadas são esperadas até a próxima e depois encontra o momento em que isso
acontece, com a solução exata para uma reta (E. Çinlar, *Introduction to Stochastic Processes*, 1975).

## Antes de usar

- Ele só diz quando: não envia requisições nem olha o relógio.
- **Cada chegada é independente das outras.** O tráfego real vem mais agrupado: a mesma pessoa faz várias
  requisições seguidas, ou tenta de novo depois de um erro.
- Os ritmos são por segundo. Se os seus são por hora, divida-os por 3.600.
- Com `from_log`, use partes com 100 chegadas ou mais. As mais curtas também copiam o que naquele dia foi só
  acaso.
- A mesma semente dá as mesmas chegadas, mas os últimos dígitos podem mudar em outra plataforma.
- Se o ritmo nunca muda, basta o [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) do
  `rand_distr`. Se o seu ritmo é uma função, e não pontos, o
  [point_process](https://crates.io/crates/point_process) aceita uma, junto com o máximo dela.

## Como é testado

- Contra as mesmas chegadas calculadas com 60 dígitos em Python (mpmath): 400 perfis com ritmos de 2e-11 a 8e8,
  saltos, partes sem chegadas e inclinações quase planas. O erro é de no máximo 1 nanossegundo mais 1e-15 da
  duração do perfil.
- As esperas seguem a distribuição exponencial e as contagens, a de Poisson, segundo o
  [goodfit](https://crates.io/crates/goodfit), que percebe erros de 1%. O jeito comum não passa.
- Com perfis aleatórios: as chegadas estão em ordem, e só onde pode haver alguma. Entre dois momentos quaisquer,
  `even` dá tantas quantas são esperadas, arredondando para cima ou para baixo.

## Versão mínima de Rust suportada

Rust 1.88. Ele depende do `rand_core`.

## Como contribuir

Relatos de bugs, ideias e pull requests são bem-vindos. Leia primeiro o [CONTRIBUTING.md](../CONTRIBUTING.md) e
use as [Discussions](https://github.com/fernandodilland/arrivals/discussions) para perguntas.

## Licença

O [arrivals](https://github.com/fernandodilland/arrivals) é distribuído sob a [licença MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
