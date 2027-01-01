import { planRoutes } from "./routes.js";
import { strangersLeftBy } from "./scan.js";

const LAST_LEVEL = 6;
/** The first letter falls among the stars, and the second one tells where they led. */
const LETTERS_OF_A_LEVEL = 2;
/** A player can dodge it that long. */
const MOST_SECONDS_WITH_THE_FIREBALL = 20;
/** The fireball comes before the fifth. */
const MOST_LETTERS = 4;
/** The next level chooses between so many states. With more, the page would freeze. */
const MOST_STRANGERS = 8000;
/** One more letter leaves one state in about 45. */
const MOST_STATES_FOR_A_LETTER = 45;

/**
 * The only thing that the player has to do or to tell now. Its `kind` is one of:
 *
 * - `effect`, `letter` with its number, `letterName`, `points`: tell what appears, in the order of the game
 * - `kill` the `enemies`, and `isHurried` when it must be before the stars
 * - `leave` after some `bombs`, to follow the `route`, if there is one
 * - `promise`: the `object` must appear now. Then `won`
 * - `wait` for the search, `lost` or `over`
 *
 * `isSearching` and `hasFailed` tell about the search for the dice.
 */
export function nextStep(situation, { levels, stock, wanted, isSearching = false, hasFailed = false }) {
  const { phase, level, enemies } = situation;
  if (situation.promise === "kept") return { kind: "won" };
  if (situation.hasGivenUp) return { kind: "lost" };
  const isBlind = isSearching || phase === "searching";
  if (hasFailed || (!isBlind && isLost(situation))) return { kind: "lost" };
  const object = isBlind ? null : promisedBy(situation, { stock, wanted });
  if (object) return { kind: "promise", object };
  if (level > LAST_LEVEL) return { kind: "over" };

  const route = isBlind || isAGuess(situation) ? null : routeToFollow(situation, { levels, stock, wanted });
  const isHurried = situation.starsAreToCome && !situation.isLate && route?.stages[0].pace === "fast";
  const question = enemies === 0 || isHurried ? null : nextQuestion(situation, { isBlind, stock });
  if (question) return question;
  if (isSearching && level > situation.firstLevel) return { kind: "wait" };
  if (enemies === 0) return { kind: "leave", bombs: route?.stages[0].bombs ?? 0, route };
  return { kind: "kill", enemies, isHurried, route };
}

/** What the player tells after a fight, all at once. The letters that fell meanwhile rolled the dice too. */
export function afterAFight({ bombs, landings, letters, deaths }) {
  const times = (count, event) => Array(count).fill(event);
  return [
    ...times(bombs, { type: "bomb" }),
    ...times(landings, { type: "landing" }),
    ...times(letters, { type: "fall", cell: null }),
    ...times(deaths, { type: "death" }),
  ];
}

/** The events of the first level that a search uses: the next ones come while it runs, or after it. */
export function cluesAmong(events) {
  const firstOther = events.findIndex(({ type }) => !["sighting", "fall"].includes(type));
  return firstOther < 0 ? events : events.slice(0, firstOther);
}

/** Whether the clues are good enough for the few seconds of a search. */
export function isWorthASearch(situation, stock) {
  return situation.falls.length >= LETTERS_OF_A_LEVEL && strangersLeftBy(situation, stock) < MOST_STRANGERS;
}

function isLost({ phase, state }) {
  return phase === "lost" || state === null;
}

function promisedBy({ phase, promise, expected, isAGuess, falls }, { stock, wanted }) {
  if (phase !== "arrived" || promise !== "open" || isAGuess || falls.length > 0) return null;
  const drawn = wanted.kinds.map((kind) => stock[kind].candidates.find(({ id }) => id === expected[kind === "effects" ? "effect" : "points"]));
  return drawn.find(({ rarity }) => wanted.rarities.includes(rarity)) ?? null;
}

/** Another level often gives a better route than a long series of bombs under the fireball. */
function routeToFollow(situation, game) {
  const [best] = planRoutes({ ...situation, hasJustArrived: situation.starsAreToCome }, game);
  return best && best.secondsWithTheFireball <= MOST_SECONDS_WITH_THE_FIREBALL ? best : null;
}

function isAGuess({ phase, hesitates, isAGuess: wasAGuess }) {
  return phase === "following" ? hesitates : wasAGuess;
}

function nextQuestion(situation, { isBlind, stock }) {
  const { falls, asked, hesitates } = situation;
  const letter = { kind: "letter", number: falls.length + 1 };
  if (isBlind || hesitates) {
    if (falls.length === 0 && !asked.includes("effect")) return { kind: "effect" };
    if (falls.length === 1 && !asked.includes("letter")) return { kind: "letterName" };
    if (falls.length === 1 && !asked.includes("points")) return { kind: "points" };
  }
  if (falls.length < LETTERS_OF_A_LEVEL) return letter;
  return needsAnotherLetter(situation, { isBlind, stock }) ? letter : null;
}

function needsAnotherLetter({ phase, falls, candidates, hesitates, level, firstLevel, ...situation }, { isBlind, stock }) {
  if (isBlind) return level === firstLevel && !isWorthASearch({ ...situation, falls, level }, stock);
  return phase === "following" && hesitates && candidates.length <= MOST_STATES_FOR_A_LETTER && falls.length < MOST_LETTERS;
}
