// A player who follows the orders of the tool, in a game whose dice roll behind their back.
import { Chances } from "../site/domain/chances.js";
import { afterADeath, afterAFight, afterALetter, isSearching, nextStep } from "../site/domain/coach.js";
import { COSTS } from "../site/domain/costs.js";
import { Dice, advanceBy } from "../site/domain/dice.js";
import { enterLevel } from "../site/domain/entry.js";
import { Journey } from "../site/domain/journey.js";
import { ROLLS_OF_A_FALL } from "../site/domain/level.js";
import { keyOf, scan } from "../site/domain/scan.js";
import { usualStateAfterTheStars } from "../site/domain/stars.js";
import { beside, completeStock, levels } from "./games.js";

const AROUND = 2000;
const FRAMES_BEFORE_A_LETTER = 80;
const wanted = { kinds: ["effects", "points"], rarities: [5, 6] };

const CAREFUL = { click: (cell) => cell, tell: (fight) => fight };
/** Accepted to show where the first letters land. */
export const PRECISE = { ...CAREFUL, asksForPlaces: true };
/** Lets the fireball kill Igor when the tool wants it. */
export const BRAVE = { ...PRECISE, livesToLose: 1 };
/** Clicks beside each letter, and only counts the bombs that explode after the fight: none. */
export const CLUMSY = { click: (cell, level) => beside(cell, level) ?? cell, tell: (fight) => ({ ...fight, bombs: 0 }) };

export class Player {
  constructor(state, { click, tell, asksForPlaces = false, livesToLose = 0 } = CAREFUL, level = 2) {
    this.game = { levels, stock: completeStock, findings: new Map(), asksForPlaces, livesToLose };
    this.habits = { click, tell };
    this.journey = Journey.at(level, this.game);
    this.level = level;
    this.#enter(state);
  }

  #enter(state) {
    this.beforeTheEntry = state;
    const dice = new Dice(state);
    this.drawn = enterLevel(dice, levels[this.level], completeStock);
    this.state = dice.state;
    this.stateAfterTheEntry = dice.state;
    this.lettersSeen = 0;
  }

  get step() {
    return nextStep(this.journey.situation, { ...this.game, wanted });
  }

  get situation() {
    return this.journey.situation;
  }

  tells(...events) {
    this.journey = events.reduce((journey, event) => journey.with(event), this.journey);
    return this;
  }

  /** The search finds the right state only: the other ones are far away. */
  waitsForTheSearch() {
    const { request } = this.situation;
    const range = { from: Math.max(1, this.beforeTheFirstSearch - AROUND), to: this.beforeTheFirstSearch + AROUND };
    this.game.findings.set(keyOf(request), Chances.among(scan(request, range)));
    const { events } = this.journey;
    this.journey = Journey.at(2, this.game);
    return this.tells(...events);
  }

  rolls(type) {
    this.state = advanceBy(this.state, COSTS[type].rolls);
    return this;
  }

  does(type) {
    return this.rolls(type).tells({ type });
  }

  leavesAfter(bombs) {
    this.#enterNext(advanceBy(this.state, bombs));
    return this.tells(...Array(bombs).fill({ type: "bomb" }), { type: "departure" });
  }

  /** The letters go on falling, every 10 seconds, until the fireball comes. */
  diesAfter(bombs, { told = bombs } = {}) {
    const LETTERS_BEFORE_THE_DEATH = 6;
    this.state = advanceBy(this.state, bombs);
    while (this.lettersSeen < LETTERS_BEFORE_THE_DEATH) this.letterBeforeTheDeath = this.#watchesALetter();
    return this.rolls("deathWithTheFireball").tells(...afterADeath({ bombs: told }));
  }

  #enterNext(state) {
    this.level++;
    this.#enter(state);
  }

  /** Does what the card says, once. */
  obeys() {
    const { step } = this;
    const answers = {
      effect: () => this.sees({ effect: this.drawn.effect }),
      letterName: () => this.sees({ letter: this.drawn.letter }),
      points: () => this.sees({ points: this.drawn.points }),
      letter: () => this.seesTheLetter(step.number),
      kill: () => this.fights(step),
      die: () => this.diesAfter(step.bombs),
      leave: () => this.leavesAfter(step.bombs),
    };
    if (!answers[step.kind]) throw new Error(`Nothing to obey: ${step.kind}`);
    this.beforeTheFirstSearch = this.level === 2 ? this.beforeTheEntry : this.beforeTheFirstSearch;
    return answers[step.kind]();
  }

  obeysUntil(isOver) {
    const MOST_STEPS = 60;
    for (let count = 0; count < MOST_STEPS && !isOver(this); count++) {
      if (isSearching(this.situation)) this.waitsForTheSearch();
      else this.obeys();
    }
    return this;
  }

  sees(clues) {
    return this.tells({ type: "sighting", sighting: clues });
  }

  seesTheLetter(number = this.lettersSeen + 1) {
    let cell = null;
    while (this.lettersSeen < number) cell = this.#watchesALetter();
    return this.tells(...afterALetter(number, this.habits.click(cell, levels[this.level]), this.situation));
  }

  #watchesALetter() {
    this.lettersSeen++;
    if (this.lettersSeen === 2) this.state = usualStateAfterTheStars(this.afterTheEntry);
    if (this.lettersSeen === 1) this.afterTheEntry = this.state;
    const state = this.lettersSeen === 1 ? sparkle(this.state, FRAMES_BEFORE_A_LETTER) : this.state;
    if (this.lettersSeen > 1) this.state = advanceBy(state, ROLLS_OF_A_FALL);
    return levels[this.level].landingFrom(state);
  }

  #waitsForTheSecondLetter() {
    while (this.lettersSeen < 2) this.#watchesALetter();
    this.tells(...afterALetter(2, null, this.situation));
  }

  fights({ enemies = 1, isExact = true, isAfterTheStars = false } = {}) {
    if (isAfterTheStars) this.#waitsForTheSecondLetter();
    const fight = { bombs: enemies * 2, landings: 0, letters: 0, deaths: enemies };
    for (let count = 0; count < enemies; count++) this.rolls("bomb").rolls("bomb").rolls("death");
    const told = this.habits.tell(fight);
    return this.tells(...afterAFight({ ...told, landings: isExact ? told.landings : null }));
  }
}

function sparkle(start, frames) {
  const STARS = 4;
  const dice = new Dice(start);
  for (let frame = 0; frame < frames; frame++) if (dice.roll(STARS) === 0) dice.state = advanceBy(dice.state, STARS);
  return dice.state;
}
