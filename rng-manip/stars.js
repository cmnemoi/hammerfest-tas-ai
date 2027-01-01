import { Dice, advanceBy } from "./dice.js";
import { ROLLS_OF_A_FALL } from "./level.js";

/** The effect object sparkles from the 8th to the 16th second. A letter falls at the 10th. */
const FRAMES_BEFORE_THE_LETTER = 80;
const FRAMES_AFTER_THE_LETTER = 240;
/** The game does not always draw exactly 40 frames per second. */
const FRAMES_OF_DOUBT = 3;

const CHANCES_OF_A_STAR = 4;
const ROLLS_OF_A_STAR = 4;

const WAYS_THROUGH_THE_STARS = (2 * FRAMES_OF_DOUBT + 1) ** 2;

/**
 * The states that the dice can have after the first letters of a level, from the state after its entry.
 * A letter that is null was not seen.
 */
export function statesAfterTheStars(afterTheEntry, [firstCell, ...nextCells], level) {
  const reached = new Set();
  for (const beforeTheLetter of statesWhileSparkling(afterTheEntry, FRAMES_BEFORE_THE_LETTER)) {
    if (!couldReceive(level, firstCell, beforeTheLetter)) continue;
    const afterTheLetter = advanceBy(beforeTheLetter, ROLLS_OF_A_FALL);
    for (const afterTheStars of statesWhileSparkling(afterTheLetter, FRAMES_AFTER_THE_LETTER)) {
      const settled = stateAfterFalls(afterTheStars, nextCells, level);
      if (settled !== null) reached.add(settled);
    }
  }
  return [...reached];
}

/** How many different states we try for one state after the entry. */
export const waysThroughTheStars = WAYS_THROUGH_THE_STARS;

/** The state after the stars when the game draws exactly 40 frames per second. */
export function usualStateAfterTheStars(afterTheEntry) {
  const beforeTheLetter = sparkle(afterTheEntry, FRAMES_BEFORE_THE_LETTER);
  return sparkle(advanceBy(beforeTheLetter, ROLLS_OF_A_FALL), FRAMES_AFTER_THE_LETTER);
}

/** The state after letters that fall without any other roll, or null when one of them lands elsewhere. */
export function stateAfterFalls(state, cells, level) {
  let reached = state;
  for (const cell of cells) {
    if (!couldReceive(level, cell, reached)) return null;
    reached = advanceBy(reached, ROLLS_OF_A_FALL);
  }
  return reached;
}

export function couldReceive(level, cell, state) {
  return cell === null || level.receives(cell, state);
}

function* statesWhileSparkling(start, usualFrames) {
  let state = sparkle(start, usualFrames - FRAMES_OF_DOUBT);
  yield state;
  for (let frame = 0; frame < 2 * FRAMES_OF_DOUBT; frame++) {
    state = sparkle(state, 1);
    yield state;
  }
}

function sparkle(start, frames) {
  const dice = new Dice(start);
  for (let frame = 0; frame < frames; frame++) {
    if (dice.roll(CHANCES_OF_A_STAR) === 0) dice.state = advanceBy(dice.state, ROLLS_OF_A_STAR);
  }
  return dice.state;
}
