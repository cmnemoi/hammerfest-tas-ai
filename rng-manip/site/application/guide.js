import { Chances } from "../domain/chances.js";
import { isSearching, nextStep } from "../domain/coach.js";
import { Journey } from "../domain/journey.js";
import { livesAtTheStart } from "../domain/quests.js";
import { keyOf } from "../domain/scan.js";
import { Stock } from "../domain/stock.js";

export const FIRST_LEVEL = 2;
/** A game saved by an older version tells its events in another way. */
const VERSION = 6;
const RARITIES = [5, 6];
const KINDS = { effects: ["effects"], everything: ["effects", "points"] };
/** `missingQuests` is null until the player tells them, and `livesToLose` until they want to keep some lives. */
const DEFAULT_CHOICES = { kinds: "everything", missingQuests: null, livesToLose: null, asksForPlaces: true };
const DEAF = { stepChanged() {}, learned() {}, searchMoved() {} };

/**
 * A game that the tool follows, from the choices of the player to the object. It knows nothing of a browser:
 *
 * - `memory` keeps the game when the page is closed: `read()` and `write(game)`
 * - `searchForTheDice(request, { tellProgress })` gives the pairs of a state and its weight
 * - the listener hears `stepChanged` when the player did the step, `learned` when something new came while they were busy
 *   with it, and `searchMoved` with the progress of the search
 */
export class Guide {
  #levels;
  #memory;
  #searchForTheDice;
  #listener = DEAF;
  #game = newGame();
  #search = null;
  /** What the searches found, by the key of their request. */
  #findings = new Map();
  #journey = null;

  constructor({ levels, memory, searchForTheDice }) {
    this.#levels = levels;
    this.#memory = memory;
    this.#searchForTheDice = searchForTheDice;
  }

  /** The game that was going on, if this version can read it. */
  resume(kept = null) {
    const saved = this.#memory.read() ?? {};
    this.#game = newGame([kept, saved].find((known) => known?.version === VERSION) ?? questsOf(saved));
    this.#journey = null;
    this.#goOn();
  }

  listen(listener) {
    this.#listener = listener;
  }

  get snapshot() {
    return this.#game;
  }

  get levels() {
    return this.#levels;
  }

  /* What the player chose */

  get hasStarted() {
    return this.#game.hasStarted;
  }

  get kinds() {
    return this.#game.kinds;
  }

  get asksForPlaces() {
    return this.#game.asksForPlaces;
  }

  get knowsTheQuests() {
    return this.#game.missingQuests !== null;
  }

  get missingQuests() {
    return this.#game.missingQuests ?? [];
  }

  get mostLives() {
    return livesAtTheStart(this.missingQuests);
  }

  /** By default, all the lives that the quests give: no game goes far enough to miss them. */
  get livesToLose() {
    return this.#game.livesToLose ?? this.mostLives;
  }

  get stock() {
    return Stock.without(this.missingQuests);
  }

  choose(choices) {
    this.#game = { ...this.#game, ...choices };
    this.#save();
  }

  /** Other quests give other lives. */
  chooseQuests(missingQuests) {
    this.choose({ missingQuests, livesToLose: null });
  }

  /** From a profile. Null when the player wants to give another one. */
  learnQuests(missingQuests) {
    this.chooseQuests(missingQuests);
    this.#listener.stepChanged();
  }

  keepTheOtherLives() {
    this.#game = { ...this.#game, keepsTheirLives: true };
    this.#changeStep();
  }

  /* What the player does */

  start() {
    if (!this.knowsTheQuests) return;
    this.#journey = null;
    this.#game = { ...this.#game, hasStarted: true, answers: [] };
    this.#changeStep();
  }

  startAgain() {
    this.#journey = null;
    this.#game = newGame(choicesOf(this.#game));
    this.#changeStep();
  }

  answer(noted, ...events) {
    this.#note({ noted, events });
    this.#changeStep();
  }

  win(object, noted) {
    this.#note({ noted, events: [{ type: "won" }], prize: object.id });
    this.#changeStep();
  }

  /** Something happened that the step did not ask for. */
  tellASurprise(noted, event) {
    this.#note({ noted, events: [event] });
    this.#goOn();
    this.#listener.learned();
  }

  goBack() {
    if (this.#game.answers.length > 0) this.#game = { ...this.#game, answers: this.#game.answers.slice(0, -1) };
    else this.#game = newGame(choicesOf(this.#game));
    this.#changeStep();
  }

  get lastAnswer() {
    return this.#game.answers.at(-1) ?? null;
  }

  /* Where the game is */

  get situation() {
    return this.#journeyNow().situation;
  }

  get step() {
    return this.hasStarted ? nextStep(this.situation, this.#rules) : { kind: "start" };
  }

  /** Between 0 and 1. Null when nothing is searched. */
  get progress() {
    return this.#search?.progress ?? null;
  }

  get #rules() {
    return {
      levels: this.#levels,
      stock: this.stock,
      wanted: { kinds: KINDS[this.kinds], rarities: RARITIES },
      missingQuests: this.missingQuests,
      livesToLose: this.#game.keepsTheirLives ? 0 : this.livesToLose,
      asksForPlaces: this.asksForPlaces,
    };
  }

  /** Each answer is a group of events, so that going back takes the whole of it. */
  #note(answer) {
    this.#game = { ...this.#game, answers: [...this.#game.answers, answer] };
  }

  #changeStep() {
    this.#goOn();
    this.#listener.stepChanged();
  }

  #goOn() {
    this.#save();
    this.#searchIfThereAreNewClues();
  }

  #save() {
    this.#memory.write(this.#game);
  }

  /** Goes on from the last journey, unless the player took an answer back. */
  #journeyNow() {
    const events = this.#game.answers.flatMap((answer) => answer.events);
    const last = this.#journey;
    const isTheSameStart = last !== null && last.events.length <= events.length && last.events.every((event, index) => event === events[index]);
    const start = isTheSameStart ? last : Journey.at(FIRST_LEVEL, { ...this.#rules, findings: this.#findings });
    this.#journey = events.slice(start.events.length).reduce((journey, event) => journey.with(event), start);
    return this.#journey;
  }

  #searchIfThereAreNewClues() {
    const { situation } = this;
    if (!this.hasStarted || !isSearching(situation)) {
      this.#search = null;
      return;
    }
    const key = keyOf(situation.request);
    if (this.#search?.key !== key) this.#searchFor(situation.request, key);
  }

  async #searchFor(request, key) {
    const search = { key, progress: 0 };
    this.#search = search;
    const tellProgress = (progress) => {
      search.progress = progress;
      if (this.#search === search) this.#listener.searchMoved(progress);
    };
    const found = await this.#searchForTheDice(request, { tellProgress });
    this.#findings.set(key, Chances.among(found));
    if (this.#search !== search) return;
    this.#search = null;
    this.#journey = null;
    this.#goOn();
    this.#listener.learned();
  }
}

function newGame(kept = {}) {
  return { version: VERSION, hasStarted: false, answers: [], keepsTheirLives: false, ...DEFAULT_CHOICES, ...kept };
}

/** They stay for the next game. */
function choicesOf({ kinds, missingQuests, livesToLose, asksForPlaces }) {
  return { kinds, missingQuests, livesToLose, asksForPlaces };
}

/** They stay true when the tool changes. */
function questsOf({ missingQuests = null }) {
  return { missingQuests };
}
