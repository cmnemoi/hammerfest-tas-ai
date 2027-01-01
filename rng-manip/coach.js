import { isBlind } from "./journey.js";
import { planRoutes } from "./routes.js";

const LAST_LEVEL = 6;
/** The first letter falls among the stars, and the second one tells where they led. */
const LETTERS_OF_A_LEVEL = 2;
/** Nobody likes to wait for more. */
const MOST_LETTERS = 3;
/** One more letter makes the right state about 20 times more likely than the others. */
const LEAST_CERTAINTY_FOR_A_LETTER = 0.05;

/**
 * The only thing that the player has to do or to tell now. Its `kind` is one of:
 *
 * - `effect`, `letter` with its number, `letterName`, `points`: tell what appears, in the order of the game
 * - `kill` the `enemies`. `isHurried` when it must be before the stars, `isAfterTheStars` when
 *   the second letter must fall first, `isExact` when each roll of the fight matters
 * - `die`: explode about some `bombs` far from the enemies, then let the fireball kill Igor, who gets one more minute here
 * - `leave` after some `bombs`, to follow the `route`, if there is one
 * - `promise`: the `object` must appear now. Then `won`
 * - `wait` for the search, or `over`
 */
export function nextStep(situation, game) {
  const { stock, wanted, asksForPlaces } = game;
  const { level, enemies } = situation;
  if (situation.promise === "kept") return { kind: "won" };
  const object = isBlind(situation) ? null : promisedBy(situation, { stock, wanted });
  if (object) return { kind: "promise", object };
  if (level > LAST_LEVEL) return { kind: "over" };

  const route = situation.isSure ? routeToFollow(situation, game) : null;
  const isHurried = enemies > 0 && canHurry(situation) && route?.stages[0].pace === "fast";
  const question = enemies === 0 || isHurried ? null : nextQuestion(situation, asksForPlaces);
  if (question) return { ...question, route };
  if (isSearching(situation) && level > situation.request.level) return { kind: "wait" };
  if (route?.deaths > 0) return { kind: "die", bombs: route.stages[0].bombs, enemies, route };
  if (enemies === 0) return { kind: "leave", bombs: route?.stages[0].bombs ?? 0, route };
  const isAfterTheStars = !isHurried && situation.falls.length < LETTERS_OF_A_LEVEL;
  return { kind: "kill", enemies, isHurried, isAfterTheStars, isExact: situation.isSure, route };
}

/** What the player tells after a fight, all at once. The letters that fell meanwhile rolled the dice too. */
export function afterAFight({ bombs, landings = null, letters, deaths }) {
  const times = (count, event) => Array(count).fill(event);
  return [
    ...times(bombs, { type: "bomb" }),
    ...(landings === null ? times(deaths, { type: "someLandings" }) : times(landings, { type: "landing" })),
    ...times(letters, { type: "fall", cell: null }),
    ...times(deaths, { type: "death" }),
  ];
}

/** What the player tells when the fireball killed Igor, and the enemies are still alive. The next letter corrects the count. */
export function afterADeath({ bombs }) {
  return [{ type: "aboutBombs", count: bombs }, { type: "deathWithTheFireball" }];
}

/** What the player tells about a letter, even when nobody asked about the ones before. */
export function afterALetter(number, cell, { falls }) {
  const unseen = Math.max(0, number - falls.length - 1);
  return [...Array(unseen).fill(null), cell].map((seen) => ({ type: "fall", cell: seen }));
}

export function isSearching({ request, phase }) {
  return phase === "searching" && request !== null;
}

function promisedBy({ phase, promise, expected, isSure, falls }, { stock, wanted }) {
  if (phase !== "arrived" || promise !== "open" || !isSure || falls.length > 0) return null;
  const drawn = wanted.kinds.map((kind) => stock[kind].candidates.find(({ id }) => id === expected[kind === "effects" ? "effect" : "points"]));
  return drawn.find(({ rarity }) => wanted.rarities.includes(rarity)) ?? null;
}

function routeToFollow(situation, game) {
  const [best] = planRoutes({ ...situation, hasJustArrived: situation.phase === "arrived" && situation.enemies > 0, canHurry: canHurry(situation), livesToLose: (game.livesToLose ?? 0) - (situation.livesLost ?? 0) }, game);
  return best ?? null;
}

function canHurry({ phase, isLate, isUnverified }) {
  return phase === "arrived" && !isLate && !isUnverified;
}

function nextQuestion(situation, asksForPlaces) {
  if (situation.phase === "lost") return null;
  if (isBlind(situation) && !asksForPlaces) return questionWithoutPlaces(situation);
  const hasWhatTheSearchNeeds = situation.request?.level === situation.level;
  if (hasWhatTheSearchNeeds) return null;
  return isBlind(situation) ? questionOfASearch(situation) : questionToConfirm(situation);
}

/** The place of a letter only helps once the objects of two levels left few states. */
function questionWithoutPlaces({ level, falls, asked, sighting, request }) {
  if (request !== null) return request.level === level ? questionAboutTheSecondLetter(falls) : null;
  return asked.includes("effect") && sighting.effect === null ? null : questionAboutTheEntry(asked);
}

function questionAboutTheEntry(asked) {
  if (!asked.includes("effect")) return { kind: "effect" };
  if (!asked.includes("letter")) return { kind: "letterName" };
  if (!asked.includes("points")) return { kind: "points" };
  return null;
}

function questionAboutTheSecondLetter(falls) {
  return falls.length < LETTERS_OF_A_LEVEL ? { kind: "letter", number: LETTERS_OF_A_LEVEL } : null;
}

/** To find the places, the search needs everything. Without the effect object, the next level is a better place to start. */
function questionOfASearch({ falls, asked, sighting, request }) {
  if (!asked.includes("effect")) return falls.length === 0 ? { kind: "effect" } : null;
  if (sighting.effect === null) return null;
  if (falls.length === 0) return { kind: "letter", number: 1 };
  if (falls.length < LETTERS_OF_A_LEVEL && !asked.includes("letter")) return { kind: "letterName" };
  if (falls.length < LETTERS_OF_A_LEVEL && !asked.includes("points")) return { kind: "points" };
  const lettersNeeded = request === null ? MOST_LETTERS : LETTERS_OF_A_LEVEL;
  return falls.length < lettersNeeded ? { kind: "letter", number: falls.length + 1 } : null;
}

/** An object is easier to tell than a place: we ask for the places last. */
function questionToConfirm({ falls, lastDeath, asked, isSure, isUnverified, certainty }) {
  if ((!isSure || isUnverified) && falls.length === 0) {
    const question = questionAboutTheEntry(asked);
    if (question) return question;
  }
  const question = questionAboutTheSecondLetter(falls);
  if (question) return question;
  const isWorthALetter = !isSure && certainty >= LEAST_CERTAINTY_FOR_A_LETTER && falls.length - lastDeath.falls < MOST_LETTERS;
  return isWorthALetter ? { kind: "letter", number: falls.length + 1 } : null;
}
