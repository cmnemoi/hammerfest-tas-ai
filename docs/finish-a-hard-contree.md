# Finish a hard contrée of the players

This guide is for the contrées where staying alive is already hard, such as [La Grotte des Héros](grotte-des-heros.md). You need `mise run setup`.

## Add the contrée

1. Put its source in `games/` as a submodule, and what the server of Eternalfest says about it in `simulator/games/NAME.json`. Add it to `simulator/game_files.py`.
2. Write its own rules in `fast-game/src/contrees/NAME.rs`, and nowhere else: [the rules of the game](how-it-works.md) are common to all the contrées.
3. Describe its superplay in `tas/NAME.py`, as `tas/grotte.py` does: its levels, the places that Igor has to visit, and what the fast game needs to know about his arrival. Add it to `tas/superplays.py`.

The option `boost` is on by default. Igor runs 1.3 times as fast with it.

## Look for the missing rules

Do this before you search a route. A wrong rule costs hours later, because the search loves it.

Record 12 games at random in a level of the real game, then compare them with the fast game:

```console
python tas/record_scenes.py 3 12 build/recordings --superplay grotte_des_heros --options boost
(cd fast-game && cargo test --release --test like_the_real_game random_games -- --ignored)
```

The test tells the first frame that differs. Read the source of the game for the missing rule, and keep the recording as a test. A shield, with `--shield 400`, lets Igor live longer: he meets more enemies.

## Chain the levels

Search the levels 0 to 20, and write the route in a new file:

```console
mise run finish-contree grotte_des_heros 0 20 build/grotte.json
```

For each level, four hunts of [different styles](how-it-works.md#three-styles-of-hunts) [kill the fruits one by one](how-it-works.md#how-the-fast-game-finishes-a-hard-level) at the same time. The real game plays the quickest routes. The next level starts from several arrivals: the quickest one, and another end of the same route.

Count 5 to 10 minutes per level and per arrival on 4 cores.

The file is written after each level. Stop when you want, and give the same file with a later first level to go on. The levels after the last one that you ask for leave the file.

| Option | Default | What it does |
|---|---|---|
| `--hunts` | 4 | The hunts at the same time, from each arrival |
| `--passes` | 1 | How many times a hunt in crowds goes through the level. The other hunts make as many passes as they can in the same time |
| `--first-seed` | 0 | Another one finds other ways |
| `--arrivals-kept` | 1 | The quickest arrivals from which the next level is searched |
| `--other-entrances` | 1 | The other ends of a level, to enter the next one elsewhere |

## When the real game refuses a route

The command says so, and goes on with the next routes. It also writes the level in `build/recordings`. The test of the previous section then tells where the two games part. Correct the rule before you go on: the next levels have the same enemies.

## When no hunt finds a way out

The command tries 16 seeds from each arrival, then stops. `build/hunts/` tells how far each hunt went. Look at the fruits that are left at the end of each pass:

- Always the same one, out of reach: add the level to `levels_that_need_an_ambush` in `tas/NAME.py`. Igor then waits until another enemy comes near it.
- Never the same one: give more hunts, or another first seed.
- None of this helps: look at the level. It may need an idea that the search does not have, such as the ice that goes through the ceiling in [level 16 of La Grotte des Héros](grotte-des-heros.md#how-it-was-found).

## Finish the run

1. Rooms without enemies need no hunt. Try the keys in the real game, and add them to the last level of the route.
2. Copy the route to the file that `tas/NAME.py` names. Play it from the menu with `mise run play NAME`: it fails if Igor dies or misses a place.
3. Make it shorter with `mise run shorten NAME`. This keeps the luck and the place of Igor at each exit.
4. Add the run to the matrix of `.github/workflows/ci-cd.yaml`, and [film it](film-a-run.md).
