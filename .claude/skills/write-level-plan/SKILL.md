---
name: write-level-plan
description: Write or change the plan of a Hammerfest level (analysis/plans/NNN.toml), in the one format that the linter, the fast game and later libTAS understand. Use whenever you analyse a level, set a target for it, or compare a route with its plan.
---

# Write the plan of a level

A plan says how to finish one level: a few steps, where Igor is at each of them, and by which frame.
It never copies the record. The search finds the exact keys, not you.

## The format

One TOML file per level, `analysis/plans/011.toml` for level 11. All the fields are required, and there are no others.

```toml
level = 11
idea = "One bomb at the top freezes the apple, which falls and sweeps the bottom row."
record_frame = 345    # when the record leaves the level
target_frame = 210    # when we want to leave it

[[steps]]
name = "first bomb"
when = "bombs == 1"   # what must be true in the game
columns = [0, 2]      # where Igor is: first and last column, 0 to 19
rows = [0, 4]         # first and last row, -11 to 27
before_frame = 58
```

- Frame 1 is the first frame where the enemies are there. There are 40 frames in a second.
- `when` compares `bombs` (in flight), `frozen` or `enemies` (still on the screen, falling ones included) with a
  number, or `bomb_kind` with `classic`, `black`, `blue` or `green`. Join several with ` and `.
- If only the place matters, write `when = "enemies >= 1"`.
- The last step is the way out: `enemies == 0`, down to row 27, at the target frame.

## How to work

1. Read `analysis/levels/NNN.txt` (map, script, keys of the record) and `analysis/plans/REGLES.md` (rules of the game).
2. Compare the order of the kills: a slower way out can be worth it if the enemies die sooner, and the other way round.
   The level ends one frame after the last enemy, or when Igor reaches the bottom, whichever is later.
3. Never count on luck. Igor arrives where he left the previous level, and its dice go on. So a plan cannot choose a
   start, a direction for the enemies, or a place for Igor.
4. Write 3 to 6 steps, then check the file:

```sh
python tas/check_plans.py
```

5. If `tas/route.json` has a route for this level, compare it with the plan:

```sh
python tas/check_plans.py --follow
```

A late step shows where the route loses time. A step "done otherwise" is not a mistake: if the route is quicker,
correct the plan.
