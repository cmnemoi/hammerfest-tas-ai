# How La Grotte des Héros is finished

[La Grotte des Héros](https://gitlab.com/eternalfest/games/grotte-des-heros) is a hard contrée: 22 levels down to a temple, then four rooms up to the throne of the heroes. Igor has three bombs at once. `mise run play grotte_des_heros` plays it from the menu.

## Goal

Finish the contrée. The AI received no hint and watched no video of it. It read the files of the game, tried keys in a copy of it, then asked the real game.

Then the AI did it again with the option `boost` (« Tornade »), which makes Igor run 1.3 times as fast. This second run is the one below. It is 3 minutes and 51 seconds shorter: Igor runs faster, and for each level the AI kept the quickest of several searches, instead of the first route that works.

## The route

`tas/grotte_des_heros.json` holds the keys, with the option `boost`. The frames go from the moment when Igor can move to his exit. A way down opens when the last fruit is dead.

| Level | Frames | Without the boost | Who has to die |
|---|---|---|---|
| 0 | 1271 | 1595 | 7 fruits |
| 1 | 1498 | 1599 | 7 fruits and a crawler |
| 2 | 595 | 821 | 7 fruits |
| 3 | 725 | 1120 | 7 fruits and a crawler |
| 4 | 1565 | 2085 | 7 fruits |
| 5 | 667 | 840 | A lemon, among ten saws |
| 6 | 979 | 1249 | 4 fruits and 3 crawlers |
| 7 | 806 | 1062 | 4 fruits and a crawler |
| 8 | 894 | 1165 | 6 fruits and a crawler |
| 9 | 497 | 894 | 3 fruits |
| 10 | 143 | 143 | Nobody: Igor only falls |
| 11 | 1040 | 1714 | 4 fruits and 2 crawlers |
| 12 | 1308 | 2357 | 4 fruits and 4 crawlers |
| 13 | 1333 | 2114 | 6 fruits and 3 crawlers |
| 14 | 1075 | 1340 | 5 fruits and 2 crawlers |
| 15 | 1034 | 1468 | 5 fruits and 2 crawlers |
| 16 | 1100 | 1724 | 6 fruits and a crawler |
| 17 | 1308 | 2639 | 8 fruits |
| 18 | 1422 | 1760 | 7 fruits and a crawler |
| 19 | 723 | 1060 | 8 fruits and a crawler |
| 20 | 868 | 1226 | 6 fruits and a crawler |
| 21, and the ascension | 895 | 1014 | Nobody |

Igor lands on the temple of the level 21, and a portal takes him to the first room. He runs and jumps to the right through the four rooms. Then he stands on the throne for 212 frames: the last portal takes him away, and the game ends.

## How it was found

| Levels | Search |
|---|---|
| Nearly all | The fast game hunts one fruit after the other. It keeps the situations where the fewest are left, and starts again from them. Four searches or more for each level, and the quickest one that the real game confirms wins. |
| 3, 4, 7, 11, 14, 16, 18 | At the end, `mise run shorten` removes a few more frames from them, without changing the levels that follow. |
| Some ledges that are far away | It also looks, frame by frame, for the moment when a bomb dropped in the air lifts Igor up to them. |
| 12 | The pear lives where no bomb reaches her. The search waits for another enemy above her, and freezes it: the walking bomb falls on the pear and kills her. |
| 16 | The lemon lives in a closed box above the room of the pear. Igor freezes the pear: the ice goes up through the ceiling, kills the lemon, and stays in the box. A small search made for this level then finds the bombs that kill the pear in her turn. |
| 21, and the ascension | In the real game: go right, and try each moment for each jump. |

The fast game first had to learn the rules of the contrée. When the real game refused a route, we looked for the missing rule, and wrote it down with the recording as a test. [How it works](how-it-works.md) tells the rest.

## What is not known

A quicker run exists: each search keeps the best of what it tried, and it does not try everything. The fights are still the longest part, because Igor often comes back to the same place to kill the next fruit.

The programs of the ascension and of the end of the level 16 are not in the repository: they were written for these places only.
