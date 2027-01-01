# Choose the next rare object

This guide shows how to make an object of coefficient 5 appear before level 7, in a game that you play yourself. You need no mod: the tool only asks what you see.

## Prepare the game

1. In the options of the game, turn off the details and the shaking.
2. Check that the game runs at 40 frames per second. The key F shows it.
3. Open the tool with `mise run rng-manip`, on <http://localhost:8000>.
4. Under "Tes quêtes", remove the quests that you have not done. Their objects are not in your draw.

## Find the dice at level 2

1. Keep moving, and throw no bomb. Do not take the effect object.
2. Every 10 seconds a letter falls. Click where it lands. If you did not see it, click "Pas vue".
3. Choose the two objects of the level if you know their names. You then need about 5 letters instead of 7.
4. The tool tries each of the 2,147,483,647 states of the dice. It takes between 10 and 30 seconds.

Dodge the fireball. It comes after 52 seconds with 6 lives, and after 60 seconds with 3 lives or fewer.

## Follow the route

1. The tool shows a route, and how many bombs to explode in each level. Kill the enemies one at a time: a combo changes the next entry.
2. Click a button each time that something rolls the dice: a bomb, a frozen enemy that lands, an enemy that dies.
3. Click each letter that falls. It corrects a mistake of one or two bombs. If the tool still hesitates between several states, wait for the next letter before you kill the last enemy.
4. Once the level is clear, explode the bombs that are left. Their number is exact.
5. Leave the level, then click "J'entre au niveau…". The tool tells which letter and which objects you must see. If you see others, choose them: the tool corrects itself.

When a route passes through the stars of an effect object, explode no bomb between the 8th and the 16th second.

In level 6, do not go through the blue ray at the bottom left. Igor then throws blue bombs, and they never roll the dice.

## When the fireball comes before the end

The tool prefers the routes that end before the fireball. About one game in three has none: the tool then warns you. You can also go on to the next level, where a better route often appears. Dodge the fireball while you throw the last bombs. It comes even when the level is clear, and it rolls the dice at least 155 times if Igor dies.

## If the dice are lost

Throw no more bombs, click "Repartir des prochaines lettres", and give the next 6 letters.
