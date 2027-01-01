# How the order 82.2 is done

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). Inside the game, it is level 44 of dimension 1. `mise run play order_82.2` plays it from the menu.

## Goal

Kill five enemies in this order: the litchis that start at (6, 14) and (16, 11), the kiwi at (18, 17), then the litchis at (8, 17) and (5, 8). The big crystal is then worth 62,500 points.

Places are in tiles, from the top left corner. The rules that put the level back to its beginning are those of [the order 15.11.1](order-15.11.1.md#goal).

## What the level allows

- The only void is the hole at columns 9 and 10, at the bottom.
- No enemy falls into it alone: the litchis jump over it.
- A litchi must die with its shell. So Igor needs a frozen enemy that hits the litchi at a speed of 4 or more.
- Only the kiwi can be this enemy. A bomb would take the shell off a litchi.
- The kiwi must die third. So she has to stun the first two litchis and stay out of the hole.
- She must also stun the last two litchis before she dies.
- She leaves her room by herself, then goes down to the bottom.

## The route

`tas/order_82.2.json` holds the keys, with the options `boost` and `insight`. Frames are counted from the moment the level becomes playable.

| Frame | What happens |
|---|---|
| 0-470 | Igor goes down. The kiwi and the first litchi reach the bottom on their own. |
| 485 | The frozen kiwi slides to the left above the hole, and knocks the first litchi. |
| 511 | The first litchi dies. The kiwi is safe on the left side. |
| 905 | Igor freezes the kiwi again. The three other litchis are at the bottom, near the hole. |
| 967 | She flies to the right above the hole, and knocks the second litchi. |
| 971 | The same throw knocks the third litchi. |
| 992 | The second litchi dies, and the kiwi knocks the last one. |
| 1014 | The kiwi slides back into the hole, and dies third: ice falls faster than a litchi. |
| 1016, 1018 | The last two litchis die, in order. |
| 1027 | Igor, who climbed meanwhile, takes the crystal: 62,500 points. |

The second warning of the level comes near frame 1655, with a ball of fire. The order must end before.

## What is not known

1027 frames is the quickest route found, not a proven best. It comes from 15 minutes of an earlier version of `tas/find_order.py`, on 4 cores. [`mise run shorten`](find-a-route.md#make-a-run-shorter-without-searching-it-again) then took 3 frames off. Igor waits for the litchis during most of the level: another way to use the dice may bring them to the hole sooner.
