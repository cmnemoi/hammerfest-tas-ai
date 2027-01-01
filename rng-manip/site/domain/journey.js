import { Chances } from "./chances.js";
import { chanceOfARoughClick } from "./clicks.js";
import { COSTS, SECONDS_TO_KILL, SLIPS, aboutBombs, secondsPerBomb } from "./costs.js";
import { Dice, advanceBy } from "./dice.js";
import { agrees, enterLevel, glanceAt } from "./entry.js";
import { ROLLS_OF_A_FALL } from "./level.js";
import { keyOf, requestFor, requestThroughTwoLevels } from "./scan.js";
import { statesAfterTheStars } from "./stars.js";

/** From there, we act as if the likeliest state was the right one. */
const SURE = 0.75;
const SURE_OF_A_COUNT = 0.5;

/** A letter falls among the stars, and the next one after them. */
const FALLS_TO_PASS_THE_STARS = 2;
const MOST_DEPARTURES_WITHOUT_A_CLUE = 40;
/** Compared with the likeliest one. */
const NEGLIGIBLE = 1e-7;

const SECONDS_BETWEEN_LETTERS = 10;
/** The fireball comes between the 52nd and the 60th second, and needs 4 more to catch Igor. */
const SECONDS_UNTIL_THE_FIREBALL_KILLS = 60;
/** A letter can fall just before or just after the death, and the player ignores the one that is already there. */
const LETTERS_NOT_COUNTED = Chances.among([[-2, 3], [-1, 42], [0, 42], [1, 10], [2, 3]]);
/** The player shows the letter that was there before the death, and not the first one after it. */
const CHANCE_OF_AN_OLD_LETTER = 0.1;

const NOTHING_SEEN = { letter: null, effect: null, points: null };
const NO_ROLL = Chances.certain(0);
/** Igor rolls the dice when nobody moves him for 8 seconds. */
const BOREDOM_BETWEEN_LETTERS = Chances.among([[0, 9], [1, 1]]);

/**
 * Everything that the player told since the first level, in order. The situation comes from these events only,
 * so that any of them can be undone. A player makes mistakes: each event makes some states of the dice more or less
 * likely, and never loses all of them.
 *
 * Events: `fall` with the cell of a letter, or null when nobody saw it. `sighting` of what appears in a level.
 * `departure` to the next level. `won` when the promised object came, then `onward`, or `denied` when another one came.
 * `late` when the stars begin before the enemies are dead: anything that the player saw in the level says it too.
 * `clearedEarly` when the enemies died before the letters. `aboutBombs` with a count that is not exact. And each of COSTS, for what rolls the dice.
 *
 * `doubleKill` when one bomb killed two enemies: the next level then has two different letters, and other draws.
 *
 * `game.findings` has the chances that the searches found, by the key of their request. `game.asksForPlaces` when the
 * player accepted to show where the first letters land.
 */
export class Journey {
  #game;

  constructor(events, situation, game) {
    this.events = events;
    this.situation = situation;
    this.#game = game;
  }

  static at(firstLevel, game) {
    return new Journey([], startAt(firstLevel, game), game);
  }

  with(event) {
    const events = [...this.events, event];
    const livesLost = events.filter(({ type }) => type === "deathWithTheFireball").length;
    const situation = searched(after(this.situation, event, this.#game), this.#game);
    return new Journey(events, { ...situation, livesLost }, this.#game);
  }
}

function startAt(level, { levels }) {
  return {
    level,
    enemies: levels[level].enemies,
    falls: [],
    isLate: false,
    sighting: NOTHING_SEEN,
    asked: [],
    promise: "open",
    secondsInTheLevel: 0,
    /** When Igor died, the fireball starts its minute again. The letters do not. */
    lastDeath: { seconds: 0, falls: 0 },
    deathsHere: 0,
    /** What had rolled the dice when Igor died. Null once a letter fell after that. */
    rolledBeforeTheDeath: null,
    /** What we saw in the level before, and what rolled the dice there. */
    before: null,
    ...nothingKnown,
  };
}

const nothingKnown = {
  phase: "searching",
  /** What the tool looks for. The player can go on meanwhile. */
  request: null,
  dice: null,
  /** Since we knew the dice. */
  rolled: NO_ROLL,
  arrivals: [],
  expected: null,
  state: null,
  certainty: 0,
  /** When we can act, without more clues. */
  isSure: false,
  /** When no letter fell in the level before: a fight that was not counted well could still change everything. */
  isUnverified: false,
};

/** The situation with the answer of the search, as soon as there are enough clues for one. */
function searched(situation, { stock, missingQuests, findings, asksForPlaces }) {
  if (situation.phase !== "searching" || situation.request) return situation;
  const request = (asksForPlaces ? requestFor : requestThroughTwoLevels)(situation, stock, missingQuests);
  if (request === null) return situation;
  const found = findings?.get(keyOf(request));
  if (!found) return { ...situation, request };
  if (found.isImpossible) return { ...situation, phase: "lost" };
  return asksForPlaces ? following({ ...situation, rolled: NO_ROLL }, found) : locatedAtTheEntry(situation, found);
}

function locatedAtTheEntry(situation, found) {
  const arrivals = withoutTheNegligible([...found].map(([state, chance]) => ({ state, chance, drawn: situation.sighting })));
  return located({ ...situation, phase: "arrived", hasSeenAClue: true, arrivals, rolled: NO_ROLL, isSure: certaintyOf(arrivals) >= SURE });
}

/** What each event changes. All the others only roll the dice, as COSTS says: a new one only needs its cost. */
const CHANGES = {
  fall: (situation, { cell }, game) => afterAFall(situation, cell, game),
  sighting: (situation, { sighting }, game) => afterASighting(situation, sighting, game),
  departure: (situation, _event, game) => afterADeparture(situation, game),
  late: (situation) => ({ ...situation, isLate: true }),
  won: (situation) => ({ ...situation, promise: "kept" }),
  onward: (situation) => ({ ...situation, promise: "celebrated" }),
  denied: (situation) => ({ ...situation, promise: "broken", isSure: false }),
  doubleKill: (situation) => ({ ...situation, isNextLevelStrange: true }),
  deathWithTheFireball: (situation, _event, game) => afterADeath(situation, game),
  aboutBombs: (situation, { count }, game) => afterAboutSomeBombs(situation, count, game),
  clearedEarly: (situation, { type }, game) => ({ ...afterRolls(situation, type, game), enemies: 0 }),
};

function after(situation, event, game) {
  const change = CHANGES[event.type] ?? onlyRolls;
  return change(situation, event, game);
}

function onlyRolls(situation, { type }, game) {
  return afterRolls(situation, type, game);
}

function afterRolls(situation, type, { missingQuests = [] }) {
  const secondsTaken = { bomb: secondsPerBomb(missingQuests), death: SECONDS_TO_KILL };
  return located({
    ...situation,
    enemies: type === "death" ? Math.max(0, situation.enemies - 1) : situation.enemies,
    rolled: situation.rolled.plus(COSTS[type].chances),
    rolledBeforeTheDeath: null,
    secondsInTheLevel: situation.secondsInTheLevel + (secondsTaken[type] ?? 0),
  });
}

function afterAboutSomeBombs(situation, count, { missingQuests = [] }) {
  const secondsInTheLevel = situation.secondsInTheLevel + count * secondsPerBomb(missingQuests);
  return located({ ...situation, rolled: situation.rolled.plus(aboutBombs(count)), secondsInTheLevel });
}

/** The letters went on falling while the player waited for the fireball. Nobody counts them. */
function afterADeath(situation, game) {
  const dead = { ...afterRolls(situation, "deathWithTheFireball", game), deathsHere: situation.deathsHere + 1 };
  if (situation.phase !== "following" || situation.enemies === 0) return dead;
  const seconds = situation.lastDeath.seconds + SECONDS_UNTIL_THE_FIREBALL_KILLS;
  const unseen = Math.max(0, Math.floor(seconds / SECONDS_BETWEEN_LETTERS) - situation.falls.length);
  const falls = [...situation.falls, ...Array(unseen).fill(null)];
  const rolls = Chances.among([...LETTERS_NOT_COUNTED].map(([more, chance]) => [Math.max(0, unseen + more) * ROLLS_OF_A_FALL, chance]));
  return located({
    ...dead,
    falls,
    rolled: dead.rolled.plus(rolls),
    rolledBeforeTheDeath: situation.rolled.plus(rolls),
    secondsInTheLevel: seconds,
    lastDeath: { seconds, falls: falls.length },
  });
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
  if (situation.phase !== "arrived") return seen;
  if (seen.falls.length === FALLS_TO_PASS_THE_STARS) return throughTheStars(seen, level);
  return { ...seen, arrivals: afterTheFight(situation), rolled: NO_ROLL };
}

/** The stars hide the small mistakes of a count. */
function afterTheFight({ arrivals, rolled }) {
  return arrivals.map((arrival) => ({ ...arrival, state: advanceBy(arrival.state, rolled.likeliest) }));
}

/** The letter tells which of the possible numbers of rolls is the right one. */
function followed(seen, cell, level) {
  const situation = { ...seen, rolledBeforeTheDeath: null };
  if (cell === null) return located({ ...situation, rolled: situation.rolled.plus(Chances.certain(ROLLS_OF_A_FALL)) });
  const slips = situation.rolled === NO_ROLL ? BOREDOM_BETWEEN_LETTERS : SLIPS;
  const fallen = { until: situation.rolled.plus(slips), since: NO_ROLL, chance: 1 };
  const stories = seen.rolledBeforeTheDeath
    ? [
        { ...fallen, chance: 1 - CHANCE_OF_AN_OLD_LETTER },
        { until: seen.rolledBeforeTheDeath.plus(slips), since: COSTS.deathWithTheFireball.chances, chance: CHANCE_OF_AN_OLD_LETTER },
      ]
    : [fallen];
  const dice = situation.dice.then(function* (state) {
    for (const story of stories) yield* whereTheDiceCanBe(state, story, (landing) => chanceOfARoughClick(cell, level, landing));
  });
  return following({ ...situation, rolled: NO_ROLL }, dice);
}

/** What rolled the dice until a letter fell, and since then. */
function* whereTheDiceCanBe(start, { until, since, chance }, chanceOfTheClick) {
  for (const [rolls, chanceOfTheRolls] of until) {
    const falling = advanceBy(start, rolls);
    const weight = chance * chanceOfTheRolls * chanceOfTheClick(falling);
    for (const [more, chanceOfMore] of since) yield [advanceBy(falling, ROLLS_OF_A_FALL + more), weight * chanceOfMore];
  }
}

function throughTheStars(situation, level) {
  const [firstCell, nextCell] = situation.falls;
  const dice = chancesAfter(situation.arrivals).then((state) => statesAfterTheStars(state, firstCell, level));
  return followed({ ...situation, dice, expected: null }, nextCell, level);
}

function afterADeparture(situation, game) {
  const level = situation.level + 1;
  if (situation.isNextLevelStrange) return withNothingToSee(startAt(level, game));
  if (situation.request && situation.phase === "searching") return { ...startAt(level, game), request: situation.request };
  if (isBlind(situation)) return { ...startAt(level, game), before: memoryOf(situation) };
  const { phase, arrivals, dice, rolled, isSure } = situation;
  return arrived(
    {
      ...startAt(level, game),
      phase: "arrived",
      hasSeenAClue: false,
      departures: phase === "arrived" ? chancesAfter(arrivals) : dice,
      rollsToArrive: rolled.plus(SLIPS),
      isSure: isSure && rolled.certainty >= SURE_OF_A_COUNT,
      isUnverified: phase === "arrived",
    },
    game,
  );
}

function withNothingToSee(situation) {
  return { ...situation, asked: Object.keys(NOTHING_SEEN) };
}

function memoryOf({ level, sighting, falls, rolled }) {
  if (sighting.effect === null) return null;
  const rolls = [...rolled.plus(SLIPS)];
  return { level, sighting, passage: { hasStars: falls.length >= FALLS_TO_PASS_THE_STARS, rolls } };
}

/** Tells only what the player just saw. A clue that is null was asked, but nobody saw it. */
function afterASighting(before, clues, game) {
  const sighting = { ...before.sighting, ...clues };
  const situation = { ...before, isLate: true, sighting, asked: [...before.asked, ...Object.keys(clues)] };
  return situation.phase === "arrived" ? arrived(situation, game) : situation;
}

/** When nothing fits what the player sees, we search again from this level. */
function arrived(situation, game) {
  const { sighting, hasSeenAClue } = situation;
  const hasAClue = Object.values(sighting).some((clue) => clue !== null);
  const arrivals = hasSeenAClue
    ? situation.arrivals.filter(({ drawn }) => agrees(sighting, drawn))
    : arrivalsThatFit(hasAClue ? situation : withTheLikeliestDepartures(situation), game);
  if (arrivals.length === 0) return { ...situation, ...nothingKnown };
  const isSure = hasAClue ? certaintyOf(arrivals) >= SURE : situation.isSure;
  return located({ ...situation, arrivals, hasSeenAClue: hasAClue, isSure, isUnverified: situation.isUnverified && !(hasAClue && isSure) });
}

/** Without a clue, each of them gives many arrivals. */
function withTheLikeliestDepartures(situation) {
  return { ...situation, departures: situation.departures.narrowedTo(MOST_DEPARTURES_WITHOUT_A_CLUE) };
}

function arrivalsThatFit({ level, departures, rollsToArrive, sighting }, { levels, stock }) {
  const rolls = [...rollsToArrive].sort(([one], [other]) => one - other);
  const seemsRight = glanceAt(sighting, stock);
  const arrivals = [];
  for (const [departure, chanceOfTheDeparture] of departures) {
    let state = departure;
    let rolled = 0;
    for (const [count, chance] of rolls) {
      state = advanceBy(state, count - rolled);
      rolled = count;
      if (!seemsRight(state)) continue;
      const dice = new Dice(state);
      const drawn = enterLevel(dice, levels[level], stock);
      if (agrees(sighting, drawn)) arrivals.push({ state: dice.state, drawn, chance: chanceOfTheDeparture * chance });
    }
  }
  return withoutTheNegligible(arrivals);
}

/** The likeliest first. */
function withoutTheNegligible(arrivals) {
  const sorted = arrivals.sort((one, other) => other.chance - one.chance);
  return sorted.filter(({ chance }) => chance > sorted[0].chance * NEGLIGIBLE);
}

function certaintyOf(arrivals) {
  return arrivals[0].chance / arrivals.reduce((sum, { chance }) => sum + chance, 0);
}

function chancesAfter(arrivals) {
  return Chances.among(arrivals.map(({ state, chance }) => [state, chance]));
}

function following(situation, dice) {
  return located({ ...situation, phase: "following", dice, isUnverified: false });
}

/** Where the dice most likely are now. */
function located(situation) {
  const { phase, dice, arrivals, rolled } = situation;
  if (isBlind(situation)) return situation;
  if (phase === "following") {
    const isSure = dice.certainty >= SURE && rolled.certainty >= SURE_OF_A_COUNT;
    return { ...situation, isSure, certainty: dice.certainty, state: advanceBy(dice.likeliest, rolled.likeliest) };
  }
  const [{ state, drawn }] = arrivals;
  return { ...situation, certainty: certaintyOf(arrivals), state: advanceBy(state, rolled.likeliest), expected: drawn };
}

export function isBlind({ phase }) {
  return phase === "searching" || phase === "lost";
}
