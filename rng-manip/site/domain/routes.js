import { COSTS, ROLLS_TO_KILL, SECONDS_TO_KILL, secondsPerBomb } from "./costs.js";
import { Dice, advance, advanceBy, faceShown } from "./dice.js";
import { enterLevel } from "./entry.js";
import { ROLLS_OF_A_FALL } from "./level.js";
import { usualStateAfterTheStars } from "./stars.js";

const LAST_LEVEL = 6;

/**
 * How long we stay in a level before we kill its last enemy. The number of rolls of a stage is never sure,
 * because of the frames of the stars: we keep a few bombs to spare.
 */
export const PACES = {
  /** In the level where we are, once its stars are over. */
  now: { seconds: 0, falls: 0, spare: 0 },
  /** Before the stars and before any letter: it leaves the most time for the bombs. */
  fast: { seconds: 0, falls: 0, spare: 0 },
  /** Until the second letter: the stars roll the dice for us, then the letter tells where they are. */
  stars: { seconds: 20, falls: 2, spare: 10 },
};
/** The stars begin after 8 seconds: a person who tried could not kill two enemies before. */
const MOST_ENEMIES_IN_A_HURRY = 1;
const SPARE_PER_ENEMY = 4;
const SECONDS_BETWEEN_LEVELS = 4;

const BOMB_CHOICES = 3;

/** Farther, nobody is sure of the count, and no letter falls to correct it once the enemies are dead. */
const MOST_BOMBS_TO_COUNT = 20;

/** The fireball gets faster every 4 seconds. Until then, Igor is much faster, and after 58 seconds he is not any more. */
const SECONDS_TO_DODGE = 25;

/** Igor comes back, then two letters at most tell where the dice are. */
const SECONDS_TO_FIND_THE_DICE_AGAIN = 20;
const LETTERS_TO_FIND_THE_DICE_AGAIN = 2;
const SECONDS_OF_A_LIFE = 60;
const LETTERS_IN_A_LIFE = 6;
/** Each one is a minute in the same level. In simulated games, a fifth one almost never gave another object. */
const MOST_DEATHS_IN_A_LEVEL = 4;
/** Nobody knows exactly how many bombs exploded before a death: the last ones make up for it. */
const SPARE_AFTER_A_DEATH = 12;

/** It takes 60 seconds with 3 lives, and 52 with 6. Nobody plays exactly as quickly as we think. */
const SECONDS_BEFORE_THE_FIREBALL = 49;

/** Igor does not survive the fireball here: he can throw bombs until it reaches him. */
const SECONDS_BEFORE_A_DEATH = 58;

/** Farther, it would take a quarter of an hour. */
const FARTHEST_ROLL = 6000;

/** Where the objects are drawn, from the first roll of an entry. */
const ROLLS_UNTIL_DRAWN = { effects: 3, points: 5 };

/** The numbers of rolls after which entering a level gives a wanted object. */
export function findRareEntries(state, farthest, stock, { kinds, rarities }) {
  const searched = kinds.map((kind) => ({
    draw: stock[kind],
    winners: winnersOf(stock[kind], rarities),
    reached: advanceBy(state, ROLLS_UNTIL_DRAWN[kind]),
  }));
  const entries = [];
  for (let rolls = 0; rolls < farthest; rolls++) {
    for (const search of searched) {
      const place = faceShown(search.reached, search.draw.total);
      const winner = search.winners.find(({ start, end }) => start <= place && place < end);
      if (winner) entries.push({ rolls, object: winner.object });
      search.reached = advance(search.reached);
    }
  }
  return entries;
}

/**
 * The ways to a wanted object. Each has the stages in the levels: how long to stay, then how many bombs to explode
 * once the enemies are dead. The ones that wait for the fireball more than once are last. Before them, the ones that need
 * the fewest levels are first: a long series of bombs is better than levels that can go wrong. Then come the calm ones,
 * where no bomb explodes after the fireball has come, and those that have to dodge it for the shortest time.
 *
 * `state` is the one after the entry when we have just arrived. Otherwise the stars are already over.
 */
export function planRoutes(situation, { levels, stock, wanted, missingQuests = [] }) {
  const { state, level, enemies, secondsInTheLevel = 0, lastDeath = { seconds: 0 }, hasJustArrived = false, canHurry = false } = situation;
  const secondsOfThisLife = secondsInTheLevel - lastDeath.seconds;
  if (level > LAST_LEVEL) return [];
  const bombSeconds = secondsPerBomb(missingQuests);
  const bombsToDodge = Math.floor(SECONDS_TO_DODGE / bombSeconds);
  const game = { levels, stock, bombsToDodge, secondsPerBomb: bombSeconds, entries: findRareEntries(state, FARTHEST_ROLL, stock, wanted) };
  const start = { state, rolls: 0, seconds: 0, isCalm: true, isVerified: canHurry, stages: [] };
  const clearings = hasJustArrived
    ? clearingsOf({ level, enemies }, state, start, game)
    : [
        {
          state: advanceBy(state, enemies * ROLLS_TO_KILL),
          rolls: enemies * ROLLS_TO_KILL,
          spare: enemies * SPARE_PER_ENEMY,
          seconds: enemies * SECONDS_TO_KILL,
          isCalm: true,
          isVerified: true,
          stages: [],
          stage: { level, pace: "now" },
          calmBombs: bombsBeforeTheFireball(secondsOfThisLife + enemies * SECONDS_TO_KILL, game),
        },
      ];
  const deaths = hasJustArrived ? [] : routesThroughDeaths({ ...situation, secondsOfThisLife }, game);
  return [...clearings.flatMap((clearing) => routesFrom(clearing, game)), ...deaths]
    .sort(
      (one, other) =>
        deathsTooMany(one) - deathsTooMany(other) ||
        one.stages.length - other.stages.length ||
        one.deaths - other.deaths ||
        one.secondsWithTheFireball - other.secondsWithTheFireball ||
        one.seconds - other.seconds,
    );
}

/** One death is better than another level, but the next ones are a long wait. */
function deathsTooMany({ deaths }) {
  return Math.max(0, deaths - 1);
}

/** From a level that is clear: we look for the object in the next one, or go on through it. */
function routesFrom(clearing, game) {
  return [...routesThatEndIn(clearing, game), ...routesThroughTheNextLevel(clearing, game)];
}

/**
 * Igor can stay in the level when the fireball kills him: it then starts its minute again. An enemy must be alive, since
 * the letters only fall with one, and a letter tells where the dice are after the death.
 */
function routesThroughDeaths({ level, enemies, falls = [], secondsOfThisLife, deathsHere = 0, livesToLose = 0 }, game) {
  if (enemies === 0) return [];
  const bombsNow = bombsUntil(SECONDS_BEFORE_A_DEATH, secondsOfThisLife, game);
  const bombsOfALife = bombsUntil(SECONDS_BEFORE_A_DEATH, SECONDS_TO_FIND_THE_DICE_AGAIN, game);
  const lastBombs = Math.min(MOST_BOMBS_TO_COUNT, bombsBeforeTheFireball(SECONDS_TO_FIND_THE_DICE_AGAIN + enemies * SECONDS_TO_KILL, game));
  const mostDeaths = Math.max(0, Math.min(livesToLose, MOST_DEATHS_IN_A_LEVEL - deathsHere));
  return Array.from({ length: mostDeaths }, (_, index) => index + 1).flatMap((deaths) => {
    const letters = Math.max(0, LETTERS_IN_A_LIFE - falls.length % LETTERS_IN_A_LIFE) + (deaths - 1) * LETTERS_IN_A_LIFE + LETTERS_TO_FIND_THE_DICE_AGAIN;
    const rolls = letters * ROLLS_OF_A_FALL + deaths * COSTS.deathWithTheFireball.rolls + enemies * ROLLS_TO_KILL;
    const target = game.entries.find((entry) => entry.rolls >= rolls + SPARE_AFTER_A_DEATH);
    const bombs = target ? target.rolls - rolls : Infinity;
    if (bombs > bombsNow + (deaths - 1) * bombsOfALife + lastBombs) return [];
    return [
      {
        stages: [{ level, pace: "now", bombs: Math.min(bombsNow, bombs - SPARE_AFTER_A_DEATH) }],
        object: target.object,
        deaths,
        isCalm: true,
        secondsWithTheFireball: 0,
        seconds: deaths * SECONDS_OF_A_LIFE + bombs * game.secondsPerBomb,
      },
    ];
  });
}

function routesThatEndIn({ stage, stages, rolls, spare, seconds, isCalm, calmBombs }, { entries, secondsPerBomb, bombsToDodge }) {
  const target = entries.find((entry) => entry.rolls >= rolls + spare);
  const bombs = target ? target.rolls - rolls : Infinity;
  if (bombs > Math.min(MOST_BOMBS_TO_COUNT, calmBombs + bombsToDodge)) return [];
  return [
    {
      stages: [...stages, { ...stage, bombs }],
      object: target.object,
      deaths: 0,
      seconds: seconds + bombs * secondsPerBomb,
      isCalm: isCalm && bombs <= calmBombs,
      secondsWithTheFireball: Math.max(0, bombs - calmBombs) * secondsPerBomb,
    },
  ];
}

function routesThroughTheNextLevel(clearing, game) {
  const level = clearing.stage.level + 1;
  if (level > LAST_LEVEL) return [];
  return bombsToTry(Math.min(MOST_BOMBS_TO_COUNT, clearing.calmBombs)).flatMap((bombs) => {
    const exit = {
      state: advanceBy(clearing.state, bombs),
      rolls: clearing.rolls + bombs,
      seconds: clearing.seconds + bombs * game.secondsPerBomb + SECONDS_BETWEEN_LEVELS,
      isCalm: clearing.isCalm,
      isVerified: clearing.isVerified,
      stages: [...clearing.stages, { ...clearing.stage, bombs }],
    };
    const clearings = clearingsOf({ level, enemies: game.levels[level].enemies }, enter(level, exit.state, game), exit, game);
    return clearings.flatMap((next) => routesFrom(next, game));
  });
}

/** Each bomb before we leave moves the whole rest of the route, until an object comes within reach. */
function bombsToTry(most) {
  const tries = Array.from({ length: BOMB_CHOICES + 1 }, (_, choice) => Math.round((choice * most) / BOMB_CHOICES));
  return [...new Set(tries)];
}

function enter(level, state, { levels, stock }) {
  const dice = new Dice(state);
  enterLevel(dice, levels[level], stock);
  return dice.state;
}

/**
 * Where the dice are when the enemies of a level are dead. Nobody hurries twice in a row: no letter would have verified
 * the count of two fights.
 */
function clearingsOf({ level, enemies }, afterTheEntry, exit, game) {
  const paces = exit.isVerified && enemies <= MOST_ENEMIES_IN_A_HURRY ? ["fast", "stars"] : ["stars"];
  return paces.map((pace) => {
    const seconds = PACES[pace].seconds + enemies * SECONDS_TO_KILL;
    const state = advanceBy(stateAfterTheWait(afterTheEntry, pace), enemies * ROLLS_TO_KILL);
    return {
      ...exit,
      state,
      rolls: exit.rolls + rollsBetween(exit.state, state),
      spare: PACES[pace].spare + enemies * SPARE_PER_ENEMY,
      seconds: exit.seconds + seconds,
      isVerified: pace === "stars",
      stage: { level, pace },
      calmBombs: bombsBeforeTheFireball(seconds, game),
    };
  });
}

function bombsBeforeTheFireball(secondsInTheLevel, game) {
  return bombsUntil(SECONDS_BEFORE_THE_FIREBALL, secondsInTheLevel, game);
}

function bombsUntil(secondsAtTheEnd, secondsInTheLevel, { secondsPerBomb }) {
  return Math.max(0, Math.floor((secondsAtTheEnd - secondsInTheLevel) / secondsPerBomb));
}

function stateAfterTheWait(afterTheEntry, pace) {
  if (pace === "fast") return afterTheEntry;
  return advanceBy(usualStateAfterTheStars(afterTheEntry), (PACES[pace].falls - 1) * ROLLS_OF_A_FALL);
}

function rollsBetween(start, end) {
  let rolls = 0;
  for (let state = start; state !== end; state = advance(state)) rolls++;
  return rolls;
}

function winnersOf(draw, rarities) {
  return draw.candidates
    .filter(({ rarity }) => rarities.includes(rarity))
    .map((object) => ({ ...draw.placesOf(object.id), object }));
}
