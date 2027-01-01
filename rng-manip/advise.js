/** The tool without its page: reads answers, one JSON list of events per line, and says the next step after each. */
import { once } from "node:events";
import { availableParallelism } from "node:os";
import { createInterface } from "node:readline";
import { Worker, isMainThread, parentPort } from "node:worker_threads";

import catalogue from "./site/domain/catalogue.js";
import { Chances } from "./site/domain/chances.js";
import { isSearching, nextStep } from "./site/domain/coach.js";
import { Journey } from "./site/domain/journey.js";
import { levelsOf } from "./site/domain/level.js";
import { searchEverywhere } from "./site/application/pool.js";
import { livesAtTheStart } from "./site/domain/quests.js";
import { keyOf, scan } from "./site/domain/scan.js";
import { Stock } from "./site/domain/stock.js";

const FIRST_LEVEL = 2;
const WANTED = { kinds: ["effects", "points"], rarities: [5, 6] };

const levels = levelsOf(catalogue);
const game = { levels, stock: Stock.ofEveryQuest(), findings: new Map(), livesToLose: livesAtTheStart([]) };
const rules = { ...game, wanted: WANTED };

function startWorker() {
  const worker = new Worker(new URL(import.meta.url));
  return {
    ask: async (order) => {
      worker.postMessage(order);
      const [states] = await once(worker, "message");
      return states;
    },
    stop: () => worker.terminate(),
  };
}

/** The page searches while the player goes on. Here, everybody waits. */
async function told(events) {
  const journey = events.reduce((before, event) => before.with(event), Journey.at(FIRST_LEVEL, game));
  if (!isSearching(journey.situation)) return journey;
  const { request } = journey.situation;
  const found = await searchEverywhere(request, { startWorker, workers: availableParallelism() });
  game.findings.set(keyOf(request), Chances.among(found));
  return told(events);
}

function advice({ situation }) {
  const { level, certainty, state } = situation;
  return { step: nextStep(situation, rules), level, state, certainty };
}

if (isMainThread) {
  const events = [];
  for await (const line of createInterface({ input: process.stdin })) {
    events.push(...JSON.parse(line));
    console.log(JSON.stringify(advice(await told(events))));
  }
} else {
  parentPort.on("message", ({ request, range }) => parentPort.postMessage(scan(request, range)));
}
