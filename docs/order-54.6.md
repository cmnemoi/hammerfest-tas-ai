# How the order 54.6 is done

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). Inside the game, it is level 56 of dimension 1. `mise run play order_54.6` plays it from the menu.

## Goal

Kill eleven enemies in this order: three pears, two lemons, a pear, two litchis, two walking bombs, and the crawler. The big crystal is then worth 250,000 points.

The rules that put the level back to its beginning are those of [the order 15.11.1](order-15.11.1.md#goal).

## What the level allows

- The only void is at the bottom left, beyond a wall.
- Igor arrives with his usual bombs, which freeze. The black ray at the bottom gives him black bombs, which kill without ice.
- To reach this ray, he falls into the shaft at the left, then goes through the teleporters.
- A black bomb takes nothing off a litchi: it only pushes it. So both litchis must fall into the void with their shell.
- When a blast pushes a litchi that stands beside the wall at the bottom, the litchi rises into the ceiling, then comes out at the other side of the wall.

## The route

`tas/order_54.6.json` holds the keys, with the options `boost` and `insight`. Frames are counted from the moment the level becomes playable.

| Frame | What happens |
|---|---|
| 142 | Igor goes through the ray and gets the black bombs. |
| 313 | One bomb kills the first two pears. |
| 427 | One bomb kills the third pear, both lemons and the last pear, near the top. |
| 611 | A bomb explodes at the right of both litchis, at the bottom. |
| 619 | They go through the wall together. |
| 650 | They fall into the void, in order. |
| 651 | Both walking bombs explode. |
| 759 | A last bomb kills the crawler. |
| 794 | Igor, who climbed meanwhile, takes the crystal: 250,000 points. |

A first warning comes near frame 965. The second one brings a ball of fire near frame 1655. The order ends before both.

## What is not known

794 frames is the quickest route found, not a proven best. The search in this repository does the order from nothing, but slower: see [look for a quicker route](find-a-route.md#for-an-order). The first six deaths come from an earlier version of its strategy, and the current one did the rest from there, in 5 minutes on 4 cores. [`mise run shorten`](find-a-route.md#make-a-run-shorter-without-searching-it-again) then took 3 frames off.

The crawler dies more than 100 frames after the others. It is the first place to look for a quicker end.
