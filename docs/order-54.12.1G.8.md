# How the order 54.12.1G.8 is done

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). Inside the game, it is level 59 of dimension 1. `mise run play order_54.12.1G.8` plays it from the menu.

## Goal

Kill twelve enemies in this order: three apricots, two litchis, two crawlers, two lemons, a strawberry, a lemon and a raspberry. Each apricot that falls out of the level frees two small ones, which join the end of the order. So eighteen enemies must die. The big crystal is then worth 250,000 points.

The rules that put the level back to its beginning are those of [the order 15.11.1](order-15.11.1.md#goal).

## What the level allows

- A wall cuts the level in two, from the bottom to the third row. Igor crosses it above its top.
- The only void is at the bottom: two holes on each side of the wall. A fall there kills Igor too.
- Igor only has his usual bombs, which freeze.
- A block of ice dies when it falls into a hole, and a fast one kills what it hits.
- A bomb of Igor takes the shell of a litchi off, and that spoils the order. So a block of ice must knock each litchi, which then slides into a hole.
- One litchi is on each side of the wall, so each side needs its own block of ice.
- A raspberry leaves in pieces as soon as a bomb is near, then puts itself together somewhere else.

## The route

`tas/order_54.12.1G.8.json` holds the keys, with the options `boost` and `insight`. Frames are counted from the moment the level becomes playable.

| Frame | What happens |
|---|---|
| 207 | A bomb freezes the third apricot and a lemon, and throws them at the first apricot, which dies. |
| 297 | At the right, a small apricot in ice kills the second one. |
| 302 | The third apricot falls into a hole, 5 frames later. |
| 550 | A small apricot in ice knocks the litchi at the right. |
| 607 | This litchi falls into a hole with its shell. |
| 849 | The other litchi, knocked by ice too, falls at the left. |
| 979-986 | Both crawlers, in ice, fall one after the other. |
| 1120 | Igor has crossed the wall. The first lemon falls at the left. |
| 1349-1414 | Back at the right, ice kills the second lemon, then the strawberry. |
| 1559 | From above the wall, a bomb freezes the raspberry, which falls on the last lemon. |
| 1570 | The raspberry falls into a hole. |
| 1589-1833 | The first four small apricots die on both sides. |
| 1892 | One bomb pushes the last two into the same hole. |
| 1905 | Igor, who climbed meanwhile, takes the crystal: 250,000 points. |

A first warning comes near frame 965, and the enemies get faster. The second one brings a ball of fire near frame 1655. It hunts Igor until the end, so he has to stay away from it.

## What is not known

1905 frames is the quickest route found, not a proven best. The enemies wander on both sides of the wall, and the order changes sides eleven times. A route that ends before the ball of fire is the next thing to look for. For that, more enemies must die from the other side of the wall, as the raspberry does.
