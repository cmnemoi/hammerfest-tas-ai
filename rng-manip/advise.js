/** The tool without its page: reads answers, one JSON list of events per line, and says the next step after each. */
import { once } from "node:events";
import { availableParallelism } from "node:os";
import { createInterface } from "node:readline";
import { Worker, isMainThread, parentPort } from "node:worker_threads";

import catalogue from "./catalogue.js";
import { isWorthASearch, nextStep } from "./coach.js";
import { Journey } from "./journey.js";
import { Level } from "./level.js";
import { searchEverywhere } from "./pool.js";
import { requestFor, scan } from "./scan.js";
import { Stock } from "./stock.js";

const FIRST_LEVEL = 2;
const WANTED = { kinds: ["effects", "points"], rarities: [5, 6] };

const levels = Object.fromEntries(Object.entries(catalogue.levels).map(([number, level]) => [number, new Level(level)]));
const game = { levels, stock: Stock.ofEveryQuest(catalogue) };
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
async function searched(journey) {
  const { situation } = journey;
  const hasItsClues = situation.phase === "searching" && nextStep(situation, rules).kind === "kill";
  if (!hasItsClues || !isWorthASearch(situation, game.stock)) return journey;
  const states = await searchEverywhere(requestFor(situation), { startWorker, workers: availableParallelism() });
  return journey.with({ type: "found", states });
}

function advice({ situation }) {
  const { level, candidates, state } = situation;
  return { step: nextStep(situation, rules), level, state, candidates: candidates.length };
}

if (isMainThread) {
  let journey = Journey.at(FIRST_LEVEL, game);
  for await (const line of createInterface({ input: process.stdin })) {
    journey = await searched(JSON.parse(line).reduce((told, event) => told.with(event), journey));
    console.log(JSON.stringify(advice(journey)));
  }
} else {
  parentPort.on("message", ({ request, range }) => parentPort.postMessage(scan(request, range)));
}
