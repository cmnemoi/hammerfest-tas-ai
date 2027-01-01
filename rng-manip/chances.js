const SUM = 1;
/** Compared with the likeliest value. */
const NEGLIGIBLE = 1e-7;
const MOST_VALUES = 60_000;

/** Numbers that are possible, and how likely each one is. The dice or a count of rolls are never known for sure. */
export class Chances {
  #chances;
  #likeliest = null;

  constructor(chances) {
    this.#chances = chances;
  }

  static certain(value) {
    return new Chances(new Map([[value, SUM]]));
  }

  static uniform(first, last) {
    return Chances.among(Array.from({ length: last - first + 1 }, (_, index) => [first + index, SUM]));
  }

  /** Pairs of a value and its weight. The same value can come several times. */
  static among(weighted) {
    const weights = new Map();
    let peak = 0;
    for (const [value, weight] of weighted) {
      const sum = (weights.get(value) ?? 0) + weight;
      weights.set(value, sum);
      peak = Math.max(peak, sum);
    }
    let kept = [...weights].filter(([, weight]) => weight > peak * NEGLIGIBLE);
    if (kept.length > MOST_VALUES) kept = heaviest(kept, MOST_VALUES);
    const total = kept.reduce((sum, [, weight]) => sum + weight, 0);
    return new Chances(new Map(kept.map(([value, weight]) => [value, weight / total])));
  }

  get isImpossible() {
    return this.#chances.size === 0;
  }

  get size() {
    return this.#chances.size;
  }

  get likeliest() {
    this.#likeliest ??= [...this.#chances].reduce((best, pair) => (pair[1] > best[1] ? pair : best), [null, 0]);
    return this.#likeliest[0];
  }

  /** The chance of the likeliest value. */
  get certainty() {
    return this.chanceOf(this.likeliest);
  }

  chanceOf(value) {
    return this.#chances.get(value) ?? 0;
  }

  [Symbol.iterator]() {
    return this.#chances[Symbol.iterator]();
  }

  given(likelihoodOf) {
    return Chances.among(mapped(this, ([value, chance]) => [[value, chance * likelihoodOf(value)]]));
  }

  /** `waysFrom` gives pairs of a next value and its chance. */
  then(waysFrom) {
    return Chances.among(mapped(this, ([value, chance]) => mapped(waysFrom(value), ([next, chanceOfNext]) => [[next, chance * chanceOfNext]])));
  }

  narrowedTo(count) {
    return Chances.among(heaviest([...this], count));
  }

  plus(others) {
    return this.then((value) => mapped(others, ([other, chance]) => [[value + other, chance]]));
  }
}

function* mapped(pairs, transform) {
  for (const pair of pairs) yield* transform(pair);
}

function heaviest(weighted, count) {
  return weighted.toSorted(([, one], [, other]) => other - one).slice(0, count);
}
