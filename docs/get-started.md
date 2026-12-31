# Get started

You will install the project, watch the real game play the speedrun, then play the order 15.11.1.

You need Linux, git, a C compiler, the [libraries of Ruffle](https://github.com/ruffle-rs/ruffle/tree/master/desktop#linux) and [mise](https://mise.jdx.dev/getting-started.html).

## 1. Install

```console
git clone https://github.com/cmnemoi/hammerfest-tas-ai.git
cd hammerfest-tas-ai
mise trust
mise install
mise run setup
```

`setup` downloads the game from Eternalfest and builds Ruffle, the Flash player that runs it. The build takes several minutes. Everything goes to `build/`, because the repository holds no file of the game.

## 2. Play the speedrun

```console
mise run play speedrun
```

The game plays without a window, faster than its normal speed. You see one line per level:

```text
level 38: left after 226 frames, then 66 frames of transition
level 39: left after 383 frames, then 66 frames of transition
the real game plays the whole run in one go: 10352 frames from the menu
```

A second of the game is 40 frames. The command fails if Igor leaves a level at another frame than the one written in `tas/route.json`.

## 3. Play the order

```console
mise run play order_15.11.1
```

```text
frame 613: enemy 2 dies
frame 618: enemy 3 dies
frame 624: enemy 4 dies
frame 627: enemy 5 dies
frame 632: Igor takes the crystal, 40,000 points
```

## Next

- To see these runs, [film them](film-a-run.md) or [open them in libTAS](play-in-libtas.md).
- To find your own, [look for a quicker route](find-a-route.md).

The commands of these pages that start with `python` need [mise activated in your shell](https://mise.jdx.dev/getting-started.html#activate-mise).
