import { COSTS, SECONDS_PER_BOMB, SECONDS_TO_KILL } from "./costs.js";
import { Dice, advanceBy } from "./dice.js";
import { agrees, enterLevel } from "./entry.js";
import { ROLLS_OF_A_FALL } from "./level.js";
import { couldReceive, statesAfterTheStars } from "./stars.js";

/** How many bombs a player can forget, or count twice, between two letters. */
const MISCOUNT = 2;
/** Igor rolls the dice when nobody moves him for 8 seconds. */
const BOREDOM = 1;
/** A letter falls among the stars, and the next one after them. */
const FALLS_TO_PASS_THE_STARS = 2;
/** At most: the stars roll about 640 times. */
const ROLLS_OF_THE_STARS = 900;

const SECONDS_BETWEEN_LETTERS = 10;
const SECONDS_TAKEN = { bomb: SECONDS_PER_BOMB, death: SECONDS_TO_KILL };

const NOTHING_SEEN = { letter: null, effect: null, points: null };

/**
 * Everything that the player told since the first level, in order. The situation comes from these events only,
 * so that any of them can be undone.
 *
 * Events: `fall` with the cell of a letter, or null when nobody saw it. `found` with the states of a search.
 * `sighting` of what appears in a level. `departure` to the next level. `late` when the stars begin before the
 * enemies are dead: anything that the player saw in the level says it too. `won` when the promised object came, then
 * `onward`, or `denied` when another one came.
 * `givenUp` when the player does not know any more what happened.
 * And each of COSTS, for what rolls the dice.
 */
export class Journey {
  #game;

  constructor(firstLevel, events, game) {
    this.firstLevel = firstLevel;
    this.events = events;
    this.#game = game;
    this.situation = events.reduce((situation, event) => after(situation, event, game), {
      ...startAt(firstLevel, game),
      firstLevel,
    });
  }

  static at(firstLevel, game) {
    return new Journey(firstLevel, [], game);
  }

  with(event) {
    return new Journey(this.firstLevel, [...this.events, event], this.#game);
  }

  /** The player can go on during a search: its answer is about the moment when it started. */
  answered(whenTheSearchStarted, states) {
    const before = whenTheSearchStarted.events.length;
    const events = [...this.events.slice(0, before), { type: "found", states }, ...this.events.slice(before)];
    return new Journey(this.firstLevel, events, this.#game);
  }
}

function startAt(level, { levels }) {
  return {
    level,
    phase: "searching",
    enemies: levels[level].enemies,
    falls: [],
    sighting: NOTHING_SEEN,
    asked: [],
    promise: "open",
    isLate: false,
    hasGivenUp: false,
    countedBeforeTheStars: 0,
    secondsInTheLevel: 0,
    ...nothingKnown,
  };
}

const nothingKnown = {
  anchors: [],
  counted: 0,
  doubt: 0,
  candidates: [],
  state: null,
  /** Nothing confirmed the count since a level where no letter fell, or several states are left. */
  hesitates: false,
  /** Only when several states are left. */
  isAGuess: false,
  starsAreToCome: false,
  isBlurred: false,
};

function after(situation, event, game) {
  switch (event.type) {
    case "fall":
      return afterAFall(situation, event.cell, game);
    case "found":
      return locatedAt({ ...situation, phase: "following", counted: 0, doubt: 0 }, event.states);
    case "sighting":
      return afterASighting(situation, event.sighting);
    case "departure":
      return afterADeparture(situation, game);
    case "givenUp":
      return { ...situation, hasGivenUp: true };
    case "late":
      return { ...situation, isLate: true };
    case "won":
      return { ...situation, isLate: true, promise: "kept" };
    case "onward":
      return { ...situation, promise: "celebrated" };
    case "denied":
      return { ...situation, isLate: true, promise: "broken", hesitates: true };
    default:
      return afterRolls(situation, event.type);
  }
}

function afterRolls(situation, type) {
  const { rolls, doubt } = COSTS[type];
  const counted = {
    ...situation,
    enemies: type === "death" ? Math.max(0, situation.enemies - 1) : situation.enemies,
    counted: situation.counted + rolls,
    doubt: situation.doubt + doubt,
    secondsInTheLevel: situation.secondsInTheLevel + (SECONDS_TAKEN[type] ?? 0),
  };
  return situation.phase === "arrived" ? showArrival(counted) : locatedAt(counted, situation.anchors);
}

function afterAFall(situation, cell, game) {
  const level = game.levels[situation.level];
  const seen = {
    ...situation,
    isLate: true,
    falls: [...situation.falls, cell],
    secondsInTheLevel: (situation.falls.length + 1) * SECONDS_BETWEEN_LETTERS,
  };
  if (situation.phase === "following") return followed(seen, cell, level);
  if (["searching", "lost"].includes(situation.phase)) return seen;
  if (seen.falls.length === FALLS_TO_PASS_THE_STARS) return throughTheStars(seen, level);
  return showArrival({ ...seen, countedBeforeTheStars: situation.counted, counted: 0, doubt: 0 });
}

/** The letter tells which of the possible numbers of rolls is the right one. */
function followed(situation, cell, level) {
  if (cell === null) {
    return locatedAt({ ...situation, counted: situation.counted + ROLLS_OF_A_FALL }, situation.anchors);
  }
  const reached = waitsBefore(situation).flatMap((wait) =>
    situation.anchors
      .map((anchor) => advanceBy(anchor, wait))
      .filter((state) => couldReceive(level, cell, state))
      .map((state) => advanceBy(state, ROLLS_OF_A_FALL)),
  );
  const settled = { ...situation, counted: 0, doubt: 0 };
  return locatedAt(reached.length > 0 ? settled : { ...settled, phase: "lost" }, reached);
}

/** The most likely first. */
function waitsBefore({ counted, doubt }) {
  const miscount = counted > 0 ? MISCOUNT + doubt : 0;
  return between(counted - miscount, counted + miscount + BOREDOM)
    .filter((wait) => wait >= 0)
    .sort((one, other) => Math.abs(one - counted) - Math.abs(other - counted));
}

function throughTheStars(situation, level) {
  const { arrivals, countedBeforeTheStars, falls } = situation;
  const [firstCell, nextCell] = falls;
  const slips = countedBeforeTheStars > 0 ? [0, 1, -1] : [0];
  const afterTheStars = arrivals.flatMap(({ state }) =>
    slips.flatMap((slip) => statesAfterTheStars(advanceBy(state, countedBeforeTheStars + slip), [firstCell], level)),
  );
  return followed({ ...situation, phase: "following", starsAreToCome: false, anchors: [...new Set(afterTheStars)] }, nextCell, level);
}

function afterADeparture(situation, game) {
  const level = situation.level + 1;
  const departures = situation.phase === "arrived" ? situation.arrivals.map(({ state }) => state) : situation.anchors;
  const offsets = offsetsOfADeparture(situation).sort((one, other) => Math.abs(one) - Math.abs(other));
  const arrivals = offsets.flatMap((offset) =>
    departures.map((departure) => {
      const dice = new Dice(advanceBy(departure, situation.counted + offset));
      const drawn = enterLevel(dice, game.levels[level], game.stock);
      return { offset, drawn, state: dice.state };
    }),
  );
  const isUnchecked = situation.phase === "arrived";
  const isAGuess = isUnchecked ? situation.isAGuess : situation.hesitates;
  const hesitates = isUnchecked || situation.hesitates;
  return showArrival({
    ...startAt(level, game),
    firstLevel: situation.firstLevel,
    phase: "arrived",
    hesitates,
    isAGuess,
    arrivals,
    everyArrival: arrivals,
  });
}

function offsetsOfADeparture({ phase, falls, counted, doubt }) {
  const leavesAmongTheStars = phase === "arrived" && falls.length > 0;
  if (leavesAmongTheStars) return between(0, ROLLS_OF_THE_STARS);
  const before = Math.min(counted, MISCOUNT + doubt);
  return between(-before, MISCOUNT + doubt);
}

/** Tells only what the player just saw. A clue that is null was asked, but nobody saw it. */
function afterASighting(before, clues) {
  const sighting = { ...before.sighting, ...clues };
  const situation = { ...before, isLate: true, sighting, asked: [...before.asked, ...Object.keys(clues)] };
  if (situation.phase !== "arrived") return situation;
  const arrivals = situation.everyArrival.filter(({ drawn }) => agrees(sighting, drawn));
  const isUnsure = arrivals.length > 1;
  return showArrival({
    ...situation,
    hesitates: situation.hesitates && isUnsure,
    isAGuess: situation.isAGuess && isUnsure,
    arrivals,
  });
}

/** What the most likely arrival promises. */
function showArrival(situation) {
  const [likeliest] = situation.arrivals;
  const candidates = situation.arrivals.map(({ state }) => advanceBy(state, situation.counted));
  return {
    ...situation,
    candidates,
    state: candidates[0] ?? null,
    arrivalState: likeliest?.state ?? null,
    expected: likeliest?.drawn ?? null,
    offset: likeliest?.offset ?? null,
    starsAreToCome: situation.enemies > 0,
    isBlurred: situation.enemies === 0 && situation.falls.length > 0,
  };
}

function locatedAt(situation, anchors) {
  const candidates = [...new Set(anchors)].map((anchor) => advanceBy(anchor, situation.counted));
  return { ...situation, anchors: [...new Set(anchors)], candidates, hesitates: candidates.length > 1, state: candidates[0] ?? null };
}

function between(first, last) {
  return Array.from({ length: last - first + 1 }, (_, index) => first + index);
}
