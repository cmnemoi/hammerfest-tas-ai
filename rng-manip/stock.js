import catalogue from "./catalogue.js";
import { familiesWithout } from "./quests.js";

/** How many times an object is in the draw, by its rarity. The game calls the last one CANE: it is not the rarest. */
const WEIGHTS = { 1: 2000, 2: 1000, 3: 300, 4: 100, 5: 10, 6: 1, 7: 60 };

/** A draw where some things are more likely than others. */
export class Draw {
  #ends = [];

  constructor(candidates) {
    this.candidates = candidates;
    this.total = 0;
    for (const { weight } of candidates) {
      this.total += weight;
      this.#ends.push(this.total);
    }
  }

  drawnAt(place) {
    return this.candidates[this.#ends.findIndex((end) => place < end)];
  }

  /** The places that give this candidate. */
  placesOf(id) {
    const index = this.candidates.findIndex((candidate) => candidate.id === id);
    return index < 0 ? null : { start: this.#ends[index] - this.candidates[index].weight, end: this.#ends[index] };
  }
}

/** What the game can give to a player, who unlocks objects with quests. */
export class Stock {
  constructor({ letters, effects, points }) {
    this.letters = letters;
    this.effects = effects;
    this.points = points;
  }

  static ofEveryQuest() {
    return Stock.without([]);
  }

  static without(missingQuests) {
    const { letters, effects, points } = catalogue;
    const families = familiesWithout(missingQuests);
    const weighted = (objects) =>
      new Draw(objects.filter(({ family }) => families.has(family)).map((object) => ({ ...object, weight: WEIGHTS[object.rarity] })));
    return new Stock({
      letters: new Draw(letters.map(({ name, weight }) => ({ id: name, name, weight }))),
      effects: weighted(effects),
      points: weighted(points),
    });
  }
}
