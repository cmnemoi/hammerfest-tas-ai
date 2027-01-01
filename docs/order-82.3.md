# Why we think that the order 82.3 is impossible

The level comes from [Les derniers ordres](https://gitlab.com/eternalfest/games/derniers-ordres). The order asks for seven deaths: two pears, two kiwis, a pear, then the litchis that start at (13, 22) and (5, 7).

We looked for a route and found none. The first five enemies can die in order. The litchis cannot.

## What blocks the order

1. The contrée puts the level back to its beginning when a litchi loses its shell. So each litchi must die with it.
2. The only thing that kills a litchi with its shell is to fall out of the level. Bombs take the shell off, ice and spears only knock it.
3. Nothing falls out of this level. A wall closes each side, from the top row to the last one. The floor of row 23 joins them, without a hole.

The litchis can jump down through a floor, but only when another floor is below. Such a jump passes one floor and stops on the next one. The row 23 has nothing below, so no litchi starts this jump there.

An enemy can also enter a wall from its side, as in [the order 82.1](order-82.1.md#how-an-apricot-passes-through-the-wall). That needs a top to climb. The walls of this level reach the top of the screen, and the game makes them infinite above it.

## How we checked

| Check | Result |
|---|---|
| We read the rules of the moves in the source of the game, twice and separately | No way out |
| 24,000 random games in the fast game | No litchi leaves |
| 50 million random places and speeds of a litchi near each kind of wall | No litchi leaves |
| 1.2 billion frames where the litchi makes any move, with knocks and black bombs, at speeds of the game from 0.8 to 2.8 | No litchi leaves |
| 2.5 billion such frames where the speed jumps between 0.05 and 2.8, as with the map of the order 82.1 | No litchi leaves |
| The last check on the apricot of the order 82.1, to see if it can find a way | It finds the way through the wall |

The reading of the rules is the proof. The random games only look for a mistake in it.

## What could prove us wrong

The checks do not cover a bug in the script of the level, nor a bug that would change the memory of the game. We looked for such a bug and found no start of one: the game only receives keys, and checks the kind of its values.
