# Play a run in libTAS, or improve it

Take the movie of a run in the [last release](https://github.com/cmnemoi/hammerfest-tas-ai/releases/latest): `speedrun`, `speedrun_rng`, `speedrun_any`, `order_15.11.1`, `order_82.1`, `order_82.2`, `order_82.3`, `order_54.6`, `order_54.12.1G.8`, `cenotaphe_de_byakuren` or `grotte_des_heros`. It is the `.ltm` file whose name starts with the one of the run. You do not need to install this project.

You need [libTAS 1.4.8](https://github.com/clementgallet/libTAS/releases/tag/v1.4.8) and [Ruffle 0.8.0](https://github.com/ruffle-rs/ruffle/releases/tag/v0.8.0). With Ruffle 0.6.0, the orders fail.

You launch the game with [hammerfest-tas](https://github.com/cmnemoi/hammerfest-tas).

## 1. Give the game the right clock

The dice of the game take their seed from the clock that libTAS has at the launch. Write the clock of your movie in the preset that you launch:

```toml
clock = 2026-10-04T19:33:38.901Z
```

Most movies need this one. The table gives it for each of them. The clock written in the movie does not replace it, and 100 ms too late is enough to lose the run.

| Movie | Contrée | Options | Clock |
|---|---|---|---|
| `speedrun.ltm` | `hammerfest-deluxe` | `nightmare`, `boost`, `noeffect` | `2026-10-04T19:33:38.901Z` |
| `speedrun_rng.ltm` | `hammerfest-deluxe` | `nightmare`, `boost` | `2026-10-04T19:33:38.997Z` |
| `speedrun_any.ltm` | `hammerfest-deluxe` | `nightmare`, `boost`, `bombexpert`, `ninja` | `2026-10-04T19:33:38.950Z` |
| `order_15.11.1.ltm`, `order_82.1.ltm`, `order_82.2.ltm`, `order_82.3.ltm`, `order_54.6.ltm`, `order_54.12.1G.8.ltm` | `derniers-ordres` | `boost`, `insight` | `2026-10-04T19:33:38.901Z` |
| `cenotaphe_de_byakuren.ltm` | Le Cénotaphe de Byakuren | `boost` | `2026-10-04T19:33:38.901Z` |
| `grotte_des_heros.ltm` | La Grotte des Héros | `boost` | `2026-10-04T19:33:38.901Z` |

The presets `order-15.11.1` and `order-82.2` of `hammerfest-tas` have everything that these orders need. The orders 82.1, 82.3, 54.6 and 54.12.1G.8 have no preset yet. They need the same clock and options, so launch `order-82.2`. `hammerfest-tas` does not know Le Cénotaphe de Byakuren and La Grotte des Héros yet: give it the contrée first.

## 2. Launch the game

Start the server in a terminal:

```console
hftas serve
```

Launch the preset in another one:

```console
hftas run -g derniers-ordres order-15.11.1 -o insight
```

The option `insight` puts its number on each enemy. The run is the same without it.

## 3. Play the movie

Open the `.ltm` file in libTAS and start the game.

Wait for Igor before you fast-forward. The movie clicks on Play at frame 600, and the game starts when the server answers. In fast-forward, the answer sometimes comes one frame late, and each key is then one frame early.

For `order_82.3.ltm`, turn on the fast-forward once Igor is there, and keep it until the crystal. Otherwise libTAS waits for the real length of each frame, and two of them last 50 days together. Keep the sound at 44100 Hz, 16 bits, in stereo: with another format, libTAS may crash at these frames.

## 4. Improve it

In libTAS, stop where you want to do better, switch from playback to recording, and play on.

The keys after that point are then yours to find again. Enemies follow the dice of the game, and one more bomb is enough to change their moves. [Why the dice matter](how-it-works.md#why-the-dice-matter) tells more.
