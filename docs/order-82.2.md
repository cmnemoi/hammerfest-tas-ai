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
| 0-400 | Igor goes down. The kiwi and the first litchi reach the bottom on their own. |
| 401 | Igor freezes the kiwi above the hole. She knocks the first litchi at once. |
| 433 | The first litchi dies. The kiwi stays out of the hole. |
| 585 | The second litchi is knocked at the right of the hole. |
| 627 | It dies. |
| 656 | At the left of the hole, the third litchi is knocked. |
| 671 | So is the last one, 19 pixels further. |
| 695 | The kiwi falls out, and the third litchi right after her, in the same frame. |
| 740 | The last litchi dies. |
| 744 | Igor, who climbed meanwhile, takes the crystal: 62,500 points. |

The second warning of the level comes near frame 1655, with a ball of fire. The order must end before.

## What is not known

744 frames is the quickest route found, not a proven best. The fast game found it from nothing in about a minute and a half on 4 cores, but with a lucky seed: most of the other seeds found slower orders, or none. [`mise run shorten`](find-a-route.md#make-a-run-shorter-without-searching-it-again) then took 2 frames off.

The route before took 1027 frames. It waited until the three last litchis were near the hole, then knocked them all with one throw. Here they fall one after the other, as soon as each of them comes down.
