# Play a run in libTAS

The runs have a libTAS movie: `tas/route.ltm` for the speedrun, `tas/order_15.11.1.ltm` for the order. We tested them with libTAS 1.4.8 and Ruffle 0.8.0. With Ruffle 0.6.0, the order fails.

You launch the game with [hammerfest-tas](https://github.com/cmnemoi/hammerfest-tas).

## 1. Give the game the right clock

The dice of the game take their seed from the clock that libTAS has at the launch. Both movies need the same one:

```toml
clock = 2026-10-04T19:33:38.901Z
```

Write it in the preset that you launch. The clock written in the movie does not replace it, and 100 ms too late is enough to lose the run.

| Movie | Contrée | Options |
|---|---|---|
| `route.ltm` | `hammerfest-deluxe` | `nightmare`, `boost`, `noeffect` |
| `order_15.11.1.ltm` | `derniers-ordres` | `boost` |

The preset `order-15.11.1` of `hammerfest-tas` has everything that the order needs.

## 2. Launch the game

Start the server in a terminal:

```console
hftas serve
```

Launch the preset in another one:

```console
hftas run -g derniers-ordres order-15.11.1
```

## 3. Play the movie

Open the `.ltm` file in libTAS and start the game.

Wait for Igor before you fast-forward. The movie clicks on Play at frame 600, and the game starts when the server answers. In fast-forward, the answer sometimes comes one frame late, and each key is then one frame early.

## After you change a route

Write both movies again:

```console
python tas/libtas_movie.py
```

A test fails when a movie does not match its route.
