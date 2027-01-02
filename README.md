# hammerfest-tas-ai

[![CI/CD](https://github.com/cmnemoi/hammerfest-tas-ai/actions/workflows/ci-cd.yaml/badge.svg?branch=main)](https://github.com/cmnemoi/hammerfest-tas-ai/actions/workflows/ci-cd.yaml)
[![Ruff](https://img.shields.io/endpoint?url=https://raw.githubusercontent.com/astral-sh/ruff/main/assets/badge/v2.json)](https://github.com/astral-sh/ruff)
[![prek](https://img.shields.io/badge/hooks-prek-blue)](https://prek.j178.dev/)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)

Programs, written with an AI agent, that look for tool-assisted runs of
[Hammerfest](https://www.speedrun.com/hammerfest) and play them in the real game.

![Igor throws a frozen strawberry above the spikes. She knocks three litchis off their platform, then Igor takes the crystal.](docs/assets/order_15.11.1.webp)

- A copy of the game in Rust tries thousands of routes per second. The real game
  then plays the best ones, and only those it confirms are kept.
- Eleven runs are ready: a [speedrun](docs/results.md#the-speedrun) of levels 10 to
  103, [another one](docs/results.md#the-speedrun-with-objects) where Igor may take
  the objects, [the any% one](docs/results.md#the-any-speedrun) that skips 76 levels,
  six orders of Les derniers ordres:
  [15.11.1](docs/order-15.11.1.md), in the picture above,
  [82.1](docs/order-82.1.md), [82.2](docs/order-82.2.md), [82.3](docs/order-82.3.md),
  [54.6](docs/order-54.6.md) and [54.12.1G.8](docs/order-54.12.1G.8.md), and two whole
  contrées: [Le Cénotaphe de Byakuren](docs/cenotaphe-de-byakuren.md), about the black
  lamp, and [La Grotte des Héros](docs/grotte-des-heros.md), 22 levels full of fruits.
- Each [release](https://github.com/cmnemoi/hammerfest-tas-ai/releases) holds the
  films with their sound, and the movies for
  [libTAS](https://github.com/clementgallet/libTAS). Take a movie and
  [improve it your way](docs/play-in-libtas.md): you do not need this project.

To run the project, you need Linux, git, a C compiler, the
[libraries of Ruffle](https://github.com/ruffle-rs/ruffle/tree/master/desktop#linux)
and [mise](https://mise.jdx.dev/getting-started.html). Then
[play your first run](docs/get-started.md).

To make a TAS by hand, use [hammerfest-tas](https://github.com/cmnemoi/hammerfest-tas).

## Documentation

- [Get started](docs/get-started.md): install the project and play the speedrun
- [Play a run in libTAS, or improve it](docs/play-in-libtas.md)
- [Change the keys of a run by hand](docs/change-the-keys.md)
- [Film a run with its sound](docs/film-a-run.md)
- [Release the films](docs/release.md)
- [Look for a quicker route](docs/find-a-route.md)
- [Finish a hard contrée of the players](docs/finish-a-hard-contree.md)
- [Test an idea for the search](docs/test-a-search-idea.md)
- [Results](docs/results.md), level by level
- [Commands and files](docs/commands-and-files.md)
- [How it works](docs/how-it-works.md), and why it needs two copies of the game
- [How the order 15.11.1 is done](docs/order-15.11.1.md)
- [How the order 82.1 is done](docs/order-82.1.md), which the contrée shows as impossible
- [How the order 82.2 is done](docs/order-82.2.md)
- [How the order 82.3 is done](docs/order-82.3.md), with a wait of 50 days
- [How the order 54.6 is done](docs/order-54.6.md)
- [How the order 54.12.1G.8 is done](docs/order-54.12.1G.8.md)
- [How Le Cénotaphe de Byakuren is finished](docs/cenotaphe-de-byakuren.md), with no hint about it
- [How La Grotte des Héros is finished](docs/grotte-des-heros.md), with no hint either

## How to contribute

Install [mise](https://mise.jdx.dev/getting-started.html), fork the repository,
and run the checks:

```console
mise trust
mise run install
mise run check
```

They do not need the real game. `mise run install` also adds git hooks: they lint
each commit, and run the tests before each push.
