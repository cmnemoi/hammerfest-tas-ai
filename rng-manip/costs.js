import { Chances } from "./chances.js";
import { hasASecondBomb } from "./quests.js";

/**
 * What rolls the dice in low detail without shaking, and how many times. All of it was measured in the real game.
 * `rolls` is the usual number, and `chances` tells the other ones.
 */
export const COSTS = {
  bomb: always(1),
  /** To lift a frozen enemy rolls nothing: only its return on a platform does, even for an instant. */
  landing: always(1),
  /** Nobody asked how many times the frozen enemy landed. A good hit sends it straight into the void. */
  someLandings: { rolls: 0, chances: Chances.among([[0, 45], [1, 35], [2, 12], [3, 5], [4, 3]]) },
  /** The screen shakes for 13 frames. When the computer is slow, it can be one frame less or more. */
  death: { rolls: 50, chances: Chances.among([[46, 4], [50, 92], [54, 4]]) },
  boredom: always(1),
  igorFell: always(1),
  /** The fireball only rolls the dice when Igor dies: it explodes, and the screen shakes for 40 frames. */
  deathWithTheFireball: { rolls: 159, chances: Chances.among([[143, 1], [147, 1], [151, 4], [155, 14], [159, 60], [163, 14], [167, 6]]) },
  /** The player does not know any more what happened. */
  lostCount: { rolls: 0, chances: Chances.uniform(0, 160) },
  /** The enemies died at any time before the end of the stars, which roll about 640 times. */
  clearedEarly: { rolls: 0, chances: Chances.uniform(0, 900) },
};

/** What a player can forget or count twice. A forgotten fight or letter goes far, and is rare. */
export const SLIPS = Chances.among([
  ...Array.from({ length: 61 }, (_, index) => [index - 10, 0.0005]),
  [0, 0.72], [1, 0.08], [-1, 0.05], [2, 0.04], [-2, 0.02], [3, 0.02], [-3, 0.01], [4, 0.01], [5, 0.01], [6, 0.01],
]);

/** To kill an enemy: a bomb freezes it, then it dies at the bottom of the level. */
export const ROLLS_TO_KILL = COSTS.bomb.rolls + COSTS.death.rolls;

/**
 * The fuse of a bomb burns for 1.4 seconds. A robot needs 1.6 seconds per bomb, or 0.85 with two bombs at once, and a
 * person a little more.
 */
export function secondsPerBomb(missingQuests) {
  return hasASecondBomb(missingQuests) ? 1 : 1.7;
}

const SLIPS_PER_BOMB = 0.12;
const LARGEST_SLIP = 15;
const CHANCE_OF_A_LARGE_SLIP = 0.002;

/** Nobody counts exactly while they dodge: how many bombs exploded when the player says about `count`. */
export function aboutBombs(count) {
  const usualSlip = Math.max(1, count * SLIPS_PER_BOMB);
  const slips = Array.from({ length: 2 * LARGEST_SLIP + 1 }, (_, index) => index - LARGEST_SLIP);
  return Chances.among(
    slips
      .filter((slip) => count + slip >= 0)
      .map((slip) => [count + slip, Math.exp(-((slip / usualSlip) ** 2) / 2) + CHANCE_OF_A_LARGE_SLIP]),
  );
}

/** To freeze an enemy, and to push it out of the level. */
export const SECONDS_TO_KILL = 5;

function always(rolls) {
  return { rolls, chances: Chances.certain(rolls) };
}
