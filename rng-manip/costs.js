/**
 * What rolls the dice in low detail without shaking, and how many times. All of it was measured in the real game.
 * `doubt` tells how far from the usual number of rolls the game can go, for reasons that nobody sees.
 */
export const COSTS = {
  bomb: { rolls: 1, doubt: 0 },
  landing: { rolls: 1, doubt: 0 },
  death: { rolls: 50, doubt: 4 },
  boredom: { rolls: 1, doubt: 0 },
  igorFell: { rolls: 1, doubt: 0 },
  /** The fireball only rolls the dice when Igor dies: it explodes. */
  deathWithTheFireball: { rolls: 155, doubt: 12 },
};

/** To kill an enemy: a bomb freezes it, it lands on a platform, then it dies at the bottom of the level. */
export const ROLLS_TO_KILL = COSTS.bomb.rolls + COSTS.landing.rolls + COSTS.death.rolls;

/** With two bombs at once: 30 of them explode in 25 seconds. */
export const SECONDS_PER_BOMB = 0.85;

/** To freeze an enemy, and to push it out of the level. */
export const SECONDS_TO_KILL = 5;
