# arrivals

[English](../README.md) · [Español](README.es.md) · [Português](README.pt-BR.md) · **Français** · [Deutsch](README.de.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

[![Software License](https://img.shields.io/badge/license-MIT-brightgreen.svg?style=social)](../LICENSE)
[![crates.io version](https://img.shields.io/crates/v/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![crates.io downloads](https://img.shields.io/crates/d/arrivals?style=social&logo=rust)](https://crates.io/crates/arrivals)
[![docs.rs](https://img.shields.io/docsrs/arrivals?style=social&logo=docsdotrs)](https://docs.rs/arrivals)
[![CI](https://img.shields.io/github/actions/workflow/status/fernandodilland/arrivals/ci.yml?style=social&logo=githubactions&label=CI)](https://github.com/fernandodilland/arrivals/actions/workflows/ci.yml)

Des moments d'arrivée aléatoires pour les tests de charge et les simulations, avec un rythme qui change :
rampes, paliers, pics et journées entières.

## Utilisation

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

(5 par seconde, avec un pic de 100 par seconde qui dure 10 secondes)

Chaque point est un moment et son rythme, en arrivées par seconde. Ils sont reliés par des droites, et deux
points au même moment forment un saut.

```rust
let monday = Profile::from_log(times, day, 24 * 12)?; // the rates of a real day, every 5 minutes
let double = monday.scaled(2.0)?.repeat();            // twice as many, day after day
double.random(rng);                                   // different each time
double.even();                                        // without randomness
monday.expected(nine..ten);                           // how many there are, on average

Profile::steady(20.0, minute)?;
Profile::ramp(0.0, 50.0, minute)?;
```

(Les rythmes d'une vraie journée, toutes les 5 minutes ; le double, jour après jour ; différent à chaque fois ;
sans hasard ; combien il y en a, en moyenne)

Les arrivées sont des itérateurs de `Duration` depuis le début, dans l'ordre. Elles sont calculées une par une :
une journée qui en compte des millions ne prend donc pas plus de mémoire.

## Pourquoi ne pas simplement attendre selon le rythme actuel

La méthode habituelle est `sleep(-ln(u) / rate)`, avec le rythme du moment. Elle est juste si le rythme ne
change jamais. S'il change, une seule longue attente peut sauter un pic entier. Ici, il y a une requête toutes
les 5 secondes, et un pic de 6 secondes avec 4 par seconde ([peak.rs](../examples/peak.rs)) :

```text
expected in the peak: 24
waiting with the rate: 10.6 on average, and none in 30% of the runs
arrivals:              24.0 on average, and none in 0% of the runs
```

(On en attend 24 dans le pic. D'abord, l'attente selon le rythme actuel ; ensuite, ce crate : combien arrivent
en moyenne, et dans combien d'exécutions il n'en arrive aucune)

Ce crate tire au hasard le nombre d'arrivées attendues jusqu'à la prochaine, puis trouve le moment où cela se
produit, avec la solution exacte pour une droite (E. Çinlar, *Introduction to Stochastic Processes*, 1975).

## Avant de l'utiliser

- Il dit seulement quand : il n'envoie pas de requêtes et ne regarde pas l'horloge.
- **Chaque arrivée est indépendante des autres.** Le vrai trafic est plus groupé : la même personne fait
  plusieurs requêtes de suite, ou réessaie après une erreur.
- Les rythmes sont par seconde. Si les vôtres sont par heure, divisez-les par 3 600.
- Avec `from_log`, utilisez des tranches de 100 arrivées ou plus. Les plus courtes copient aussi ce qui n'était
  que du hasard ce jour-là.
- La même graine donne les mêmes arrivées, mais les derniers chiffres peuvent changer sur une autre plateforme.
- Si le rythme ne change jamais, [`Exp`](https://docs.rs/rand_distr/latest/rand_distr/struct.Exp.html) de
  `rand_distr` suffit. Si votre rythme est une fonction et non des points,
  [point_process](https://crates.io/crates/point_process) en accepte une, avec son maximum.

## Comment il est testé

- Par rapport aux mêmes arrivées calculées avec 60 chiffres en Python (mpmath) : 400 profils avec des rythmes de
  2e-11 à 8e8, des sauts, des parties sans arrivées et des pentes presque plates. L'erreur est d'au plus 1
  nanoseconde plus 1e-15 de la durée du profil.
- Les attentes suivent la loi exponentielle et les nombres d'arrivées celle de Poisson, selon
  [goodfit](https://crates.io/crates/goodfit), qui remarque des erreurs de 1 %. La méthode habituelle échoue.
- Avec des profils aléatoires : les arrivées sont dans l'ordre, et seulement là où il peut y en avoir. Entre
  deux moments quelconques, `even` en donne autant qu'on en attend, en arrondissant vers le haut ou vers le bas.

## Version minimale de Rust prise en charge

Rust 1.88. Il dépend de `rand_core`.

## Contribuer

Les signalements de bugs, les idées et les pull requests sont les bienvenus. Lisez d'abord
[CONTRIBUTING.md](../CONTRIBUTING.md), et utilisez les
[Discussions](https://github.com/fernandodilland/arrivals/discussions) pour vos questions.

## Licence

[arrivals](https://github.com/fernandodilland/arrivals) est distribué sous la [licence MIT](../LICENSE).
Copyright (c) 2026 [Fernando Dilland](https://github.com/fernandodilland).
