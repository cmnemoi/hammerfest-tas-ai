# How Le Cénotaphe de Byakuren is finished

[Le Cénotaphe de Byakuren](https://gitlab.com/eternalfest/games/cenotaphe) is a contrée about the black lamp, known as very hard. Igor has six bombs at once, and no life to lose. `mise run play cenotaphe_de_byakuren` plays it from the menu.

## Goal

Finish the contrée. The AI received no other hint than the shortcut: K and T at the first level lead straight to the hard rooms, past the levels that teach the black lamp. It watched no video of it. It read the files of the game, tried keys in a copy of it, then asked the real game.

It is a run that finishes, not a quick one: in the room 5, Igor waits for a whole countdown above the screen.

## What the black lamp allows

- A bomb that explodes under Igor throws him up. A bomb dropped in the air also lifts him a little.
- With six bombs, he climbs without any platform: he drops one as soon as he falls again, then steps to its other side.
- In the same way, bombs push a frozen enemy up.

## The route

`tas/cenotaphe_de_byakuren.json` holds the keys, without any option. In this file, the room 1 is the level 2, and so on. The frames go from the moment when Igor can move to his exit.

| Room | Frames | What Igor does |
|---|---|---|
| 1, the cherry | 403 | He goes over the wall, freezes the cherry from below, and a second bomb pushes her into the void. He falls after her. |
| 2, the strawberry | 1252 | He goes through the teleporters and the rays that throw him, and kills the strawberry. |
| 3, the pineapple | 1512 | He freezes the pineapple, throws it up its column from below, then passes between two spears. |
| 4, the teleporters | 515 | He climbs a shaft whose floor is made of spears, and jumps into the teleporter at the top. |
| 5, the last challenge | 7256 | He must survive a countdown in a rain of meteors, with spears on the whole floor. He climbs above the screen, where the ball of fire cannot reach him, and stays there for 7135 frames. Then he dives. |
| 6, the free fall | 3523 | Nothing: he falls, and the game tells him that he has succeeded. |
| 7, the end | 3590 | He waits for the last portal, and jumps into it. The game ends there, with 83,125 points. |

In the room 5, the contrée swaps left and right at frame 3566. The keys after it are swapped too.

## How it was found

| Room | Search |
|---|---|
| 1, 2, 3 | The fast game tries many keys at each step, and keeps the situations that are the closest to the goal of the moment. |
| 4 | This search stayed stuck under a hole. A simple reflex did it: drop a bomb as soon as Igor falls, then walk to the other side. |
| 5 | The same reflex keeps Igor in the air. A search then finds the dive. |
| 6, 7 | A few tries in the real game were enough. |

The fast game first had to learn the rules of the contrée. It plays the rooms 1 to 4 exactly like the real one.

## What is not known

These programs are not in the repository: they were written for these rooms only. Nobody looked for a quicker run.
