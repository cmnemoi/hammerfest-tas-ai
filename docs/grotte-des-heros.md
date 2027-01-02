# How La Grotte des Héros is finished

[La Grotte des Héros](https://gitlab.com/eternalfest/games/grotte-des-heros) is a hard contrée: 22 levels down to a temple, then four rooms up to the throne of the heroes. Igor has three bombs at once. `mise run play grotte_des_heros` plays it from the menu.

## Goal

Finish the contrée. The AI received no hint and watched no video of it. It read the files of the game, tried keys in a copy of it, then asked the real game.

It is a run that finishes, not a quick one: it keeps the first route that works for each level.

## The route

`tas/grotte_des_heros.json` holds the keys, without any option. The frames go from the moment when Igor can move to his exit. A way down opens when the last fruit is dead.

| Level | Frames | Who has to die |
|---|---|---|
| 0 | 1595 | 7 fruits |
| 1 | 1599 | 7 fruits and a crawler |
| 2 | 821 | 7 fruits |
| 3 | 1120 | 7 fruits and a crawler |
| 4 | 2085 | 7 fruits |
| 5 | 840 | A lemon, among ten saws |
| 6 | 1249 | 4 fruits and 3 crawlers |
| 7 | 1062 | 4 fruits and a crawler |
| 8 | 1165 | 6 fruits and a crawler |
| 9 | 894 | 3 fruits |
| 10 | 143 | Nobody: Igor only falls |
| 11 | 1714 | 4 fruits and 2 crawlers |
| 12 | 2357 | 4 fruits and 4 crawlers |
| 13 | 2114 | 6 fruits and 3 crawlers |
| 14 | 1340 | 5 fruits and 2 crawlers |
| 15 | 1468 | 5 fruits and 2 crawlers |
| 16 | 1724 | 6 fruits and a crawler |
| 17 | 2639 | 8 fruits |
| 18 | 1760 | 7 fruits and a crawler |
| 19 | 1060 | 8 fruits and a crawler |
| 20 | 1226 | 6 fruits and a crawler |
| 21, and the ascension | 1014 | Nobody |

Igor lands on the temple of the level 21, and a portal takes him to the first room. He runs and jumps to the right through the four rooms. Then he stands on the throne for 212 frames: the last portal takes him away, and the game ends.

## How it was found

| Levels | Search |
|---|---|
| Nearly all | The fast game hunts one fruit after the other. It keeps the situations where the fewest are left, and starts again from them. |
| Some ledges that are far away | It also looks, frame by frame, for the moment when a bomb dropped in the air lifts Igor up to them. |
| 12 | The pear lives where no bomb reaches her. The search waits for another enemy above her, and freezes it: the walking bomb falls on the pear and kills her. |
| 16 | No trick, but many tries. Each one starts from another way to enter the level. |
| 21, and the ascension | A reflex in the real game: go right, and jump when something stops Igor. |

The fast game first had to learn the rules of the contrée. When the real game refused a route, we looked for the missing rule, and wrote it down with the recording as a test. [How it works](how-it-works.md) tells the rest.

## What is not known

Nobody looked for a quicker run. The fights are long, because Igor often comes back to the same place to kill the next fruit.

The program of the ascension is not in the repository: it was written for these rooms only.
