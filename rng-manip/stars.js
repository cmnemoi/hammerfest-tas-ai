import { Chances } from "./chances.js";
import { chanceOfAClick, isAMistake } from "./clicks.js";
import { Dice, advance, advanceBy, faceShown } from "./dice.js";
import { ROLLS_OF_A_FALL } from "./level.js";

/** The effect object sparkles from the 8th to the 16th second. A letter falls at the 10th. */
const FRAMES_BEFORE_THE_LETTER = 80;
const FRAMES_AFTER_THE_LETTER = 240;

/** The game does not always draw exactly 40 frames per second. */
const CHANCE_OF_THE_NEXT_FRAME = 0.5;
const DOUBT_BEFORE_THE_LETTER = framesOfDoubt(3);
const DOUBT_AFTER_THE_LETTER = framesOfDoubt(7);

const CHANCES_OF_A_STAR = 4;
const ROLLS_OF_A_STAR = 4;

/**
 * The states that the dice can have after the stars of a level, from the state after its entry. `firstCell` is where
 * the player saw the letter that falls among them. `isStrict` leaves out the mistakes, to search faster.
 */
export function statesAfterTheStars(afterTheEntry, firstCell, level, { isStrict = false } = {}) {
  const weighted = [];
  for (const [beforeTheLetter, chance] of whileSparkling(afterTheEntry, FRAMES_BEFORE_THE_LETTER, DOUBT_BEFORE_THE_LETTER)) {
    const chanceOfTheLetter = chanceOfAClick(firstCell, level, beforeTheLetter);
    if (isStrict && isAMistake(chanceOfTheLetter)) continue;
    const afterTheLetter = advanceBy(beforeTheLetter, ROLLS_OF_A_FALL);
    for (const [afterTheStars, chanceOfTheEnd] of whileSparkling(afterTheLetter, FRAMES_AFTER_THE_LETTER, DOUBT_AFTER_THE_LETTER)) {
      weighted.push([afterTheStars, chance * chanceOfTheLetter * chanceOfTheEnd]);
    }
  }
  return weighted;
}

/** How many times a level rolls the dice from its entry to the end of its stars, with the letter that falls among them. */
export function rollsUntilTheEndOfTheStars(afterTheEntry) {
  const weighted = [];
  const beforeTheLetter = rollsWhileSparkling(afterTheEntry, FRAMES_BEFORE_THE_LETTER, DOUBT_BEFORE_THE_LETTER);
  for (const [first, chance] of beforeTheLetter) {
    const rolls = first + ROLLS_OF_A_FALL;
    const afterTheLetter = rollsWhileSparkling(advanceBy(afterTheEntry, rolls), FRAMES_AFTER_THE_LETTER, DOUBT_AFTER_THE_LETTER);
    for (const [next, chanceOfTheEnd] of afterTheLetter) weighted.push([rolls + next, chance * chanceOfTheEnd]);
  }
  return Chances.among(weighted);
}

function rollsWhileSparkling(start, usualFrames, doubt) {
  const fewestFrames = usualFrames - (doubt.length - 1) / 2;
  const weighted = [];
  let state = start;
  let rolls = 0;
  for (let frame = 1; frame < fewestFrames + doubt.length; frame++) {
    state = advance(state);
    const hasAStar = faceShown(state, CHANCES_OF_A_STAR) === 0;
    if (hasAStar) state = advanceBy(state, ROLLS_OF_A_STAR);
    rolls += hasAStar ? 1 + ROLLS_OF_A_STAR : 1;
    if (frame >= fewestFrames) weighted.push([rolls, doubt[frame - fewestFrames]]);
  }
  return weighted;
}

/** The state after the stars when the game draws exactly 40 frames per second. */
export function usualStateAfterTheStars(afterTheEntry) {
  const beforeTheLetter = sparkle(afterTheEntry, FRAMES_BEFORE_THE_LETTER);
  return sparkle(advanceBy(beforeTheLetter, ROLLS_OF_A_FALL), FRAMES_AFTER_THE_LETTER);
}

/** `doubt` gives the chance of each number of frames, from the lowest one. */
function* whileSparkling(start, usualFrames, doubt) {
  let state = sparkle(start, usualFrames - (doubt.length - 1) / 2);
  for (const [index, chance] of doubt.entries()) {
    if (index > 0) state = sparkle(state, 1);
    yield [state, chance];
  }
}

function sparkle(start, frames) {
  const dice = new Dice(start);
  for (let frame = 0; frame < frames; frame++) {
    if (dice.roll(CHANCES_OF_A_STAR) === 0) dice.state = advanceBy(dice.state, ROLLS_OF_A_STAR);
  }
  return dice.state;
}

function framesOfDoubt(farthest) {
  const weighted = Array.from({ length: 2 * farthest + 1 }, (_, index) => [index, CHANCE_OF_THE_NEXT_FRAME ** Math.abs(index - farthest)]);
  return [...Chances.among(weighted)].map(([, chance]) => chance);
}
