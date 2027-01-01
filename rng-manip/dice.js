/** The dice of Flash Player: a shift register of 31 bits, whose state is then mixed to give the number. */

/** The dice never have the state 0: they would never leave it. */
export const NUMBER_OF_STATES = 2 ** 31;

const FEEDBACK = 0x48000000;
const POSITIVE = 0x7fffffff;

export function advance(state) {
  return state & 1 ? (state >>> 1) ^ FEEDBACK : state >>> 1;
}

/** With a negative number of rolls, the dice go back. */
export function advanceBy(state, rolls) {
  let reached = state;
  for (let roll = 0; roll < rolls; roll++) reached = advance(reached);
  for (let roll = 0; roll > rolls; roll--) reached = goBack(reached);
  return reached;
}

/** What the last roll gave, when it left the dice in this state. */
export function faceShown(state, faces) {
  return numberShown(state) % faces;
}

export class Dice {
  constructor(state) {
    this.state = state;
  }

  roll(faces) {
    if (faces <= 0) return 0;
    this.state = advance(this.state);
    return faceShown(this.state, faces);
  }
}

function goBack(state) {
  const wasOdd = (state & (POSITIVE ^ (POSITIVE >>> 1))) !== 0;
  return wasOdd ? (((state ^ FEEDBACK) << 1) | 1) & POSITIVE : (state << 1) & POSITIVE;
}

function numberShown(state) {
  const mixed = mix(Math.imul(state, 71));
  const square = Math.imul(mixed, mixed);
  const polynomial = Math.imul(Math.imul(square, 15731) + 789221, mixed) + 1376312589;
  return mix(((polynomial & POSITIVE) + mixed) | 0) & POSITIVE;
}

function mix(number) {
  return (((number << 13) ^ number) - (number >> 21)) | 0;
}
