import assert from "node:assert/strict";
import { test } from "node:test";

import { COSTS } from "../costs.js";
import { Dice, advanceBy } from "../dice.js";
import { enterLevel } from "../entry.js";
import { Journey } from "../journey.js";
import { ROLLS_OF_A_FALL } from "../level.js";
import { completeStock, gameAt, levels } from "./games.js";

const game = { levels, stock: completeStock };
const UNKNOWN = { letter: null, effect: null, points: null };

/** A player who starts at level 2, and whose dice roll for real behind their back. */
class Player {
  constructor(journey, state, level = 2) {
    this.journey = journey;
    this.state = state;
    this.level = level;
  }

  static whoFoundTheDice() {
    const { falls, afterEachFall } = gameAt(2);
    const searching = falls.reduce((journey, cell) => journey.with({ type: "fall", cell }), Journey.at(2, game));
    return new Player(searching.with({ type: "found", states: [afterEachFall.at(-1)] }), afterEachFall.at(-1));
  }

  counts(type, rolls = COSTS[type].rolls) {
    return new Player(this.journey.with({ type }), advanceBy(this.state, rolls), this.level);
  }

  forgetsToCount(type) {
    return new Player(this.journey, advanceBy(this.state, COSTS[type].rolls), this.level);
  }

  seesALetter() {
    const cell = levels[this.level].places.find((place) => levels[this.level].receives(place, this.state));
    return new Player(this.journey.with({ type: "fall", cell }), advanceBy(this.state, ROLLS_OF_A_FALL), this.level);
  }

  leaves() {
    const dice = new Dice(this.state);
    const drawn = enterLevel(dice, levels[this.level + 1], completeStock);
    const player = new Player(this.journey.with({ type: "departure" }), dice.state, this.level + 1);
    player.drawn = drawn;
    return player;
  }

  sees(clues) {
    const player = new Player(this.journey.with({ type: "sighting", sighting: { ...UNKNOWN, ...clues } }), this.state, this.level);
    player.drawn = this.drawn;
    return player;
  }
}

test("before the search, nothing is known of the dice", () => {
  const { situation } = Journey.at(2, game);
  assert.equal(situation.phase, "searching");
  assert.equal(situation.state, null);
});

test("each bomb that explodes moves the dice by one", () => {
  const player = Player.whoFoundTheDice().counts("bomb").counts("bomb");
  assert.equal(player.journey.situation.state, player.state);
});

test("an enemy that dies leaves one enemy less", () => {
  const player = Player.whoFoundTheDice().counts("bomb").counts("landing").counts("death");
  assert.equal(player.journey.situation.enemies, 0);
  assert.equal(player.journey.situation.state, player.state);
});

test("a letter finds the dice again after a bomb that nobody counted", () => {
  const player = Player.whoFoundTheDice().counts("bomb").forgetsToCount("bomb").seesALetter().seesALetter().seesALetter();
  assert.equal(player.journey.situation.state, player.state);
});

test("a letter finds the dice again after a death with the fireball, which never rolls exactly the same", () => {
  const usual = COSTS.deathWithTheFireball.rolls;
  const player = Player.whoFoundTheDice().counts("deathWithTheFireball", usual + 4).seesALetter().seesALetter().seesALetter();
  assert.ok(player.journey.situation.candidates.includes(player.state));
});

test("letters that cannot fit lose the dice", () => {
  const { falls } = gameAt(2);
  const lost = [falls[0], falls[0], falls[0], falls[0]].reduce(
    (journey, cell) => journey.with({ type: "fall", cell }),
    Player.whoFoundTheDice().journey,
  );
  assert.equal(lost.situation.phase, "lost");
});

test("when we leave a level, we know what appears in the next one", () => {
  const player = Player.whoFoundTheDice().counts("bomb").counts("death").leaves();
  const { situation } = player.journey;
  assert.equal(situation.level, 3);
  assert.equal(situation.phase, "arrived");
  assert.deepEqual(situation.expected, player.drawn);
  assert.equal(situation.enemies, levels[3].enemies);
});

test("what we see in the next level corrects what we counted", () => {
  const player = Player.whoFoundTheDice().counts("bomb").forgetsToCount("bomb").leaves();
  const corrected = player.sees(player.drawn);
  assert.equal(corrected.journey.situation.arrivalState, player.state);
  assert.equal(corrected.journey.situation.offset, 1);
});

test("the letters of the next level tell the dice after its stars", () => {
  const { beforeTheEntry, falls, afterEachFall } = gameAt(3);
  const arrived = Journey.at(2, game)
    .with({ type: "fall", cell: falls[0] })
    .with({ type: "found", states: [beforeTheEntry] })
    .with({ type: "departure" });
  const settled = falls.reduce((journey, cell) => journey.with({ type: "fall", cell }), arrived);
  assert.equal(settled.situation.phase, "following");
  assert.deepEqual(settled.situation.candidates, [afterEachFall.at(-1)]);
});

test("an enemy can die before the stars", () => {
  const player = Player.whoFoundTheDice().counts("death").leaves().counts("bomb").counts("death").leaves();
  assert.deepEqual(player.journey.situation.expected, player.drawn);
});

test("bombs can explode between the stars and the next letter", () => {
  const { beforeTheEntry, falls, afterEachFall } = gameAt(3);
  const afterTheStars = advanceBy(afterEachFall[1], -ROLLS_OF_A_FALL);
  const arrived = Journey.at(2, game)
    .with({ type: "fall", cell: falls[0] })
    .with({ type: "found", states: [beforeTheEntry] })
    .with({ type: "departure" })
    .with({ type: "sighting", sighting: gameAt(3).sighting })
    .with({ type: "fall", cell: falls[0] });
  const player = new Player(arrived, afterTheStars, 3).counts("bomb").counts("bomb").seesALetter().seesALetter();
  assert.ok(player.journey.situation.candidates.includes(player.state));
});

test("the time in a level comes from its letters, its bombs and its fights", () => {
  const atTheFifthLetter = Player.whoFoundTheDice();
  assert.equal(atTheFifthLetter.journey.situation.secondsInTheLevel, 50);
  assert.ok(atTheFifthLetter.counts("bomb").journey.situation.secondsInTheLevel > 50);
  assert.ok(atTheFifthLetter.counts("death").journey.situation.secondsInTheLevel > 52);
  assert.equal(atTheFifthLetter.leaves().journey.situation.secondsInTheLevel, 0);
});

test("the last silent level still promises what level 7 shows", () => {
  let player = Player.whoFoundTheDice();
  for (let level = 2; level < 7; level++) player = player.leaves();
  assert.deepEqual(player.journey.situation.expected, player.drawn);
});

test("the stars of a level are still to come until its enemies are dead", () => {
  const arrived = Player.whoFoundTheDice().counts("death").leaves();
  assert.equal(arrived.journey.situation.starsAreToCome, true);
  assert.equal(arrived.counts("death").journey.situation.starsAreToCome, false);
});

test("nobody can count in a level that became clear among its stars", () => {
  const amongTheStars = Player.whoFoundTheDice().leaves().seesALetter();
  assert.equal(amongTheStars.journey.situation.isBlurred, false);
  assert.equal(amongTheStars.counts("death").journey.situation.isBlurred, true);
});

test("leaving in the middle of the stars is not lost for who looks at the next level", () => {
  const { beforeTheEntry, falls, afterEachFall } = gameAt(3);
  const starsSeen = 100;
  const leaver = new Player(
    Journey.at(2, game)
      .with({ type: "fall", cell: falls[0] })
      .with({ type: "found", states: [beforeTheEntry] })
      .with({ type: "departure" })
      .with({ type: "fall", cell: falls[0] }),
    advanceBy(afterEachFall[0], starsSeen),
    3,
  ).leaves();
  const corrected = leaver.sees(leaver.drawn);
  assert.ok(corrected.journey.situation.candidates.includes(leaver.state));
});

test("the tool hesitates in a level when several states were possible before it", () => {
  const player = Player.whoFoundTheDice();
  const { situation } = player.journey;
  const stillTwo = player.journey.with({ type: "found", states: [situation.state, advanceBy(situation.state, 400)] });
  assert.ok(!situation.hesitates);
  assert.ok(stillTwo.situation.hesitates);
  assert.ok(stillTwo.with({ type: "departure" }).situation.hesitates);
  assert.ok(!player.leaves().journey.situation.hesitates);
});

test("the tool hesitates after a level where no letter fell", () => {
  const atLevel4 = Player.whoFoundTheDice().leaves().counts("death").leaves();
  assert.ok(atLevel4.journey.situation.hesitates);
});

test("clues can come one by one, and the tool remembers what it asked", () => {
  const { situation } = Journey.at(2, game)
    .with({ type: "sighting", sighting: { effect: 7 } })
    .with({ type: "sighting", sighting: { letter: null } });
  assert.deepEqual(situation.sighting, { letter: null, effect: 7, points: null });
  assert.deepEqual(situation.asked, ["effect", "letter"]);
});

test("once something has appeared in a level, it is too late for a quick kill", () => {
  const arrived = Player.whoFoundTheDice().leaves();
  assert.ok(!arrived.journey.situation.isLate);
  assert.ok(arrived.sees({ effect: null }).journey.situation.isLate);
  assert.ok(arrived.seesALetter().journey.situation.isLate);
  assert.ok(arrived.journey.with({ type: "won" }).situation.isLate);
  assert.ok(!arrived.leaves().journey.situation.isLate);
});

test("a promise that is not kept needs new clues", () => {
  const arrived = Player.whoFoundTheDice().leaves().journey;
  assert.ok(!arrived.situation.hesitates);
  assert.ok(arrived.with({ type: "denied" }).situation.hesitates);
});

test("the answer of a search takes its place after the letters that it used", () => {
  const { falls, afterEachFall } = gameAt(2);
  const searching = falls.slice(0, 4).reduce((journey, cell) => journey.with({ type: "fall", cell }), Journey.at(2, game));
  const withALateLetter = searching.with({ type: "fall", cell: falls[4] });
  const found = withALateLetter.answered(searching, [afterEachFall[3]]);
  assert.equal(found.situation.state, afterEachFall[4]);
});
