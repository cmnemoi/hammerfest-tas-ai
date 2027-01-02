# Look for a quicker route

You need `mise run setup`. Build the search once, and again after each change of `fast-game/`:

```console
(cd fast-game && cargo build --release)
```

## Make a run shorter without searching it again

Start with this one: it works for every run that the fast game can play, and it keeps the rest of the run.

```console
mise run shorten speedrun
```

It looks for [shortcuts](how-it-works.md#how-a-shortcut-keeps-the-rest-of-the-run) in each level. The real game then plays the whole run, and the program writes the route, its libTAS movie and its text if the goal comes sooner. Otherwise nothing changes.

Run it again with another seed to find other shortcuts, or ask for more searches. They go [where they are the most useful](how-it-works.md#how-the-search-for-shortcuts-chooses-its-levels). The real game plays only once, at the end:

```console
mise run shorten speedrun --searches 20 --seed 1
```

| Option | Default | What it does |
|---|---|---|
| `--searches` | 8 | The searches in each level on average. The most promising levels get more of them |
| `--changes` | 10000 | How many changes of the keys each search tries |
| `--seed` | 0 | Another one finds other shortcuts |
| `--only-write` | | Writes the shortcuts in this file, and the real game does not play |
| `--shortcuts` | | Files written with `--only-write`: the search starts from the run that they shorten |

For the speedrun, count about half an hour on 4 cores. The real game needs about 5 minutes to play it, and plays it again for each shortcut that it refuses.

An order has a single level, so give it more changes: `--changes 30000` takes less than a minute on 4 cores.

A shortcut stays close to the recorded keys. When several seeds find nothing, search the levels again as below: only a new search finds another tactic.

### Share the work between several machines

Each machine needs the same commit, but only one of them needs the real game. Give each one its own seed, and a file for its shortcuts:

```console
mise run shorten speedrun --searches 20 --seed 1 --only-write shortcuts-1.txt
```

Bring all the files to the machine that has the real game. With no search, it only puts them together, then the real game plays the run:

```console
mise run shorten speedrun --searches 0 --shortcuts shortcuts-1.txt shortcuts-2.txt shortcuts-3.txt
```

The fast game plays each shortcut again in the run of this machine, and leaves out those that do not work in it. So a file from an older route does no harm. When the real game refuses a shortcut, the next quickest one of the same level in the files replaces it, and the real game plays again.

Two machines often find the same shortcuts: twice as many machines do not save twice as many frames. To go on together, give all the files to each machine with `--shortcuts`, and another seed.

## For the speedrun

Search the levels 15 to 17, with 40 rounds for each and the 3 best arrivals kept between two levels:

```console
python tas/chain.py 15 17 40 3 tas/route.json
```

To also enter each level from 3 other places, add `--other-entrances 3`. Each entrance has its own search, so ask for fewer rounds:

```console
python tas/chain.py 15 17 14 1 tas/route.json --other-entrances 3
```

This took 1 minute and a half per level on the levels 20 to 29, and 3 minutes on the levels 60 to 69, on 4 cores, before the search became faster. It found shorter routes than a single entrance on the long levels, but not on the short ones. It also has more chances to go on when the real game refuses the routes of one entrance.

To search several times from each entrance, add `--searches 3`. Each search takes as long again, but soon keeps to its first idea, so another one may find a much quicker route. On the level 36, two searches gave 462 and 394 frames. Prefer several whole searches to shorter ones: with the same work, three searches of 5 rounds beat one of 14 rounds only 6 times out of 16.

The quickest way out of a level can be a bad way into the next one. To have a quick look at the next level from 40 arrivals, and keep the 3 best ones, add `--arrivals-scouted 40`:

```console
python tas/chain.py 92 100 14 3 tas/route.json --other-entrances 1 --searches 3 --arrivals-scouted 40
```

This left level 92 after 17 more frames, but level 93 then took 100 frames less. It is slow: count 20 to 30 minutes per level on 4 cores.

The levels before 15 keep their route. The real game plays each new one, and the program replaces `tas/route.json` after each level. The levels after 17 are gone from the file: Igor arrives there with other dice, so their old routes are lost. Search them again, or go back with git.

Level 101 has [its own search](how-it-works.md#how-igor-fights-tuberculoz), where a round is a pass over the whole fight. Each search finds another fight, a few frames quicker or slower. This takes about half an hour on 4 cores:

```console
python tas/chain.py 101 103 14 1 tas/route.json --searches 3
```

## For the speedrun with objects

The same program reads the options of the route. Without `noeffect`, it goes from umbrella to umbrella, and each route gives the next level the umbrella that it needs. With `bombexpert`, it goes through Diffiland. Search the levels 31 and 34 with 2 rounds:

```console
python tas/chain.py 31 34 2 2 tas/route_rng.json
```

Before a boss, try many states of the dice. This looks at 60 of them, then searches level 40 from the 5 best ones with 12 rounds each. It takes about 10 minutes on 4 cores:

```console
python tas/chain.py 37 40 12 5 tas/route_rng.json --arrivals-scouted 60
```

## For a hard level

When a level is too hard for the search above, [hunt its fruits one by one](how-it-works.md#how-the-fast-game-finishes-a-hard-level). Give the entrance on the input, as the route writes it, and ask for 20 passes and 4 routes:

```console
fast-game/target/release/finish_level games/grotte-des-heros/src/levels/adv_puits/04.lvl 20 4 < entrance.txt
```

It stops at the first pass that gives a route, and writes the progress of each pass. On one core, it finished 12 or 13 of the 20 levels of La Grotte des Héros that have fruits, in 2 minutes each at most. For the others, try these one after the other:

- another seed, as a third number;
- `--leaps`, when a ledge is out of reach: Igor learns to leap to it;
- `--ambushes`, when a fruit outlives all the others: Igor waits for another one to come near it.

The program only writes the routes: it does not play them in the real game. They are long, so search shorter ones afterwards.

## For an order

Search the order 15.11.1 with 30 rounds and the seed 1:

```console
python tas/find_order.py 15.11.1 30 1
```

It takes 12 minutes on 4 cores. The program replaces `tas/order_15.11.1.json` if the real game confirms a quicker order, and leaves it alone otherwise. Another seed finds other ways.

The order 82.2 is harder to find. From nothing, 300 rounds with the seed 2 do it in 1102 frames, in 10 minutes on 4 cores. But 150 rounds with the seed 1 find none: give it many rounds, and try several seeds.

For the order 54.6, 60 rounds with the seed 2 do it in 1427 frames, in 4 minutes on 4 cores.

The order 54.12.1G.8 is the longest. 60 rounds with the seed 2 find nothing quicker than its route, in 2 minutes on 4 cores. That route comes from about an hour of searches, each one started from the best beginnings of the one before. This command always starts from nothing.

Another order needs its own strategy in the search. `fast-game/src/search/order/` holds those of these four levels: `strawberry_throw.rs`, `kiwi_throws.rs`, `black_bombs.rs` and `frozen_falls.rs`.

## Then

[Film the new run](film-a-run.md). This writes its libTAS movie too.
