import { ROLLS_TO_KILL, SECONDS_PER_BOMB, SECONDS_TO_KILL } from "./costs.js";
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
  /** Before the stars and before any letter. */
  fast: { seconds: 0, falls: 0, spare: 0 },
  /** Until the second letter: the stars roll the dice for us, then the letter tells where they are. */
  stars: { seconds: 20, falls: 2, spare: 10 },
};
const SPARE_PER_ENEMY = 4;
const SECONDS_BETWEEN_LEVELS = 4;

const BOMB_CHOICES = 3;

/** It takes 60 seconds with 3 lives, and 52 with 6. Nobody plays exactly as quickly as we think. */
const SECONDS_BEFORE_THE_FIREBALL = 49;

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
 * once the enemies are dead. The calm ones, where no bomb explodes after the fireball has come, are first. Then come
 * those that have to dodge it for the shortest time.
 *
 * `state` is the one after the entry when we have just arrived. Otherwise the stars are already over.
 * When the tool `hesitates` between several states, only the letters after some stars can choose.
 */
export function planRoutes(situation, { levels, stock, wanted }) {
  const { state, level, enemies, secondsInTheLevel = 0, hasJustArrived = false, hesitates = false, isLate = false } = situation;
  if (level > LAST_LEVEL) return [];
  const game = { levels, stock, entries: findRareEntries(state, FARTHEST_ROLL, stock, wanted) };
  const start = { state, rolls: 0, seconds: 0, isCalm: true, isSure: !hesitates, stages: [] };
  const clearings = hasJustArrived
    ? clearingsOf({ level, enemies }, state, start).filter(({ stage }) => stage.pace === "stars" || !isLate)
    : [
        {
          state: advanceBy(state, enemies * ROLLS_TO_KILL),
          rolls: enemies * ROLLS_TO_KILL,
          spare: enemies * SPARE_PER_ENEMY,
          seconds: enemies * SECONDS_TO_KILL,
          isCalm: true,
          isSure: !hesitates,
          canBeTheLast: !hesitates || (level === LAST_LEVEL && enemies === 0),
          stages: [],
          stage: { level, pace: "now" },
          calmBombs: bombsBeforeTheFireball(secondsInTheLevel + enemies * SECONDS_TO_KILL),
        },
      ];
  return clearings
    .flatMap((clearing) => routesFrom(clearing, game))
    .sort((one, other) => one.secondsWithTheFireball - other.secondsWithTheFireball || one.seconds - other.seconds);
}

/** From a level that is clear: we look for the object in the next one, or go on through it. */
function routesFrom(clearing, game) {
  return [...routesThatEndIn(clearing, game), ...routesThroughTheNextLevel(clearing, game)];
}

function routesThatEndIn({ stage, stages, rolls, spare, seconds, isCalm, calmBombs, canBeTheLast }, { entries }) {
  const target = entries.find((entry) => entry.rolls >= rolls + spare);
  if (!target || !canBeTheLast) return [];
  const bombs = target.rolls - rolls;
  return [
    {
      stages: [...stages, { ...stage, bombs }],
      object: target.object,
      seconds: seconds + bombs * SECONDS_PER_BOMB,
      isCalm: isCalm && bombs <= calmBombs,
      secondsWithTheFireball: Math.max(0, bombs - calmBombs) * SECONDS_PER_BOMB,
    },
  ];
}

function routesThroughTheNextLevel(clearing, game) {
  const level = clearing.stage.level + 1;
  if (level > LAST_LEVEL) return [];
  return bombsToTry(clearing.calmBombs).flatMap((bombs) => {
    const exit = {
      state: advanceBy(clearing.state, bombs),
      rolls: clearing.rolls + bombs,
      seconds: clearing.seconds + bombs * SECONDS_PER_BOMB + SECONDS_BETWEEN_LEVELS,
      isCalm: clearing.isCalm,
      isSure: clearing.isSure,
      stages: [...clearing.stages, { ...clearing.stage, bombs }],
    };
    return clearingsOf({ level, enemies: game.levels[level].enemies }, enter(level, exit.state, game), exit).flatMap((next) => routesFrom(next, game));
  });
}

/** Each bomb before we leave moves the whole rest of the route, until an object comes within reach. */
function bombsToTry(calmBombs) {
  const tries = Array.from({ length: BOMB_CHOICES + 1 }, (_, choice) => Math.round((choice * calmBombs) / BOMB_CHOICES));
  return [...new Set(tries)];
}

function enter(level, state, { levels, stock }) {
  const dice = new Dice(state);
  enterLevel(dice, levels[level], stock);
  return dice.state;
}

/** Where the dice are when the enemies of a level are dead, for each pace. */
function clearingsOf({ level, enemies }, afterTheEntry, exit) {
  return ["fast", "stars"].map((pace) => {
    const seconds = PACES[pace].seconds + enemies * SECONDS_TO_KILL;
    const state = advanceBy(stateAfterTheWait(afterTheEntry, pace), enemies * ROLLS_TO_KILL);
    return {
      ...exit,
      state,
      rolls: exit.rolls + rollsBetween(exit.state, state),
      spare: PACES[pace].spare + enemies * SPARE_PER_ENEMY,
      seconds: exit.seconds + seconds,
      isSure: pace === "stars",
      canBeTheLast: pace === "stars" || exit.isSure,
      stage: { level, pace },
      calmBombs: bombsBeforeTheFireball(seconds),
    };
  });
}

function bombsBeforeTheFireball(secondsInTheLevel) {
  return Math.max(0, Math.floor((SECONDS_BEFORE_THE_FIREBALL - secondsInTheLevel) / SECONDS_PER_BOMB));
}

function stateAfterTheWait(afterTheEntry, pace) {
  if (pace === "fast") return afterTheEntry;
  const nextFalls = (PACES[pace].falls - 1) * ROLLS_OF_A_FALL;
  return advanceBy(usualStateAfterTheStars(afterTheEntry), nextFalls);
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
