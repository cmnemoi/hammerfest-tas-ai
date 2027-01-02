# Reach a goal that no route shows

Use this for a new challenge: freeze several enemies together, open a portal, go through a cell. You need a level and an entrance, but no route to start from.

Build the program once, and again after each change of `fast-game/`. The levels come with `mise run install`:

```console
(cd fast-game && cargo build --release --bin find_mission)
```

## Look for a route

Freeze two enemies at the same time in the level 10, then leave:

```console
head -1 fast-game/bench/entrances.txt | fast-game/target/release/find_mission \
  hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level010.lvl \
  1000 1 4,16,64 freeze:2 exit
```

Give, in this order:

1. The file of the level.
2. The longest route, in frames.
3. A seed. Another one finds other routes.
4. How many games the search keeps, for one or more searches. Start small: `4,16,64` often finds a first route in a tenth of a second.
5. The milestones, in the order in which Igor reaches them.

The entrance goes to the standard input. Take it from `levels[].entrance` in a [route](commands-and-files.md#routes).

| Milestone | Igor reaches it when |
|---|---|
| `visit:COLUMN:ROW` | He is in this cell |
| `freeze:ENEMIES` | So many enemies are frozen at the same time |
| `portal` | The portal of the level opens |
| `exit` | He leaves the level |

A milestone does not have to last: after `freeze:2`, the enemies may melt before Igor leaves.

## Read the answer

The program tells how each search went: the games kept, the frames of the quickest route, the seconds since the start. At the end it writes this route, or nothing.

When it finds nothing:

- Try another seed, then keep more games: `64,200`.
- Allow a longer route.
- Try each milestone alone, to see which one is too hard.

No route does not prove that the goal is impossible.

Only the fast game has played this route. Play it in the real game before you use it in a run.
