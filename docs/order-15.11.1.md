# How the order 15.11.1 is done

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). Inside the game, it is level 26 of dimension 1. `mise run play order_15.11.1` plays it from the menu.

## Goal

Kill the strawberry, then the litchis that start at (5, 8), (3, 16) and (7, 13). The big crystal is then worth 40,000 points.
Places are in tiles, from the top left corner. The contrée puts the level back to its beginning when:

- an enemy dies out of order,
- a litchi loses its shell,
- Igor dies without any life left. He starts with 12.

## What the rules of the game say

Read in [hammerfest-haxe](https://gitlab.com/eternalfest/hammerfest-haxe), and seen in the real game when marked "seen".

- Classic and green bombs take the shell off. A black bomb would only stun a litchi, but none can be had here:
  the ray of the level, at (0, 18) and (0, 19), gives green bombs (seen), and Igor gets classic bombs back at each new level.
- A frozen enemy that hits a litchi at a speed of 4 or more stuns it and leaves its shell (seen).
- A spike also stuns a litchi, but the paths of the litchis never reach the spikes.
- On the bottom platforms, at columns 2-3, 6 and 9-10 of row 22, litchis keep jumping from one to the next above the
  void (seen). One that is stunned there falls into the void and dies with its shell (seen).
- The strawberry only walks between columns 16 and 18 of row 17, and leaves that room by column 19.
- Igor dies when he falls into the void while enemies are left, and loses his green bombs.

## The route

`tas/order_15.11.1.json` holds the keys. Played in one go from the menu in the real game (`mise run play order_15.11.1`),
with the options `boost` and `insight`, frames counted from the moment the level becomes playable:

| Frame | What happens |
|---|---|
| 0-560 | Igor goes to the room of the strawberry and keeps her frozen with classic bombs. By then the three litchis have come down on their own. |
| 570 | The strawberry falls along the right border, next to a classic bomb thrown just before her. |
| 579 | The bomb explodes beside her at (382, 413) and sends her left at (-22, -3), above the spikes. |
| 592 | She knocks the three litchis at once: they walk within 10 pixels of each other on columns 9 and 10. |
| 613 | The strawberry falls into the void first, because ice falls faster. |
| 618, 624, 627 | The litchis slide off the platform one after the other, in the order in which they must die. |
| 632 | Igor, who climbed meanwhile, takes the crystal: 40,000 points. |

It is the idea of the human players, without the green bombs: the fuse of a classic bomb is as good when it is timed
to the frame, and its blast is stronger.

632 frames is the quickest route found, not a proven best. `tas/find_order.py` looks for games where the three litchis
are at the bottom, then for the throw, then tries thousands of small changes before it, then takes the crystal.
From nothing, 30 rounds with the seed 0 find the order in 651 frames, in 12 minutes on 4 cores. The current route
comes from about 1.5 hours of an earlier version of this search.
