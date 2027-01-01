/** The tool without its page: reads events, one JSON per line, and answers each with the situation and the routes. */
import { once } from "node:events";
import { availableParallelism } from "node:os";
import { createInterface } from "node:readline";
import { Worker, isMainThread, parentPort } from "node:worker_threads";

import catalogue from "./catalogue.js";
import { Journey } from "./journey.js";
import { Level } from "./level.js";
import { searchEverywhere } from "./pool.js";
import { planRoutes } from "./routes.js";
import { requestFor, scan } from "./scan.js";
import { Stock } from "./stock.js";

const FIRST_LEVEL = 2;
const WANTED = { kinds: ["effects"], rarities: [5, 6] };

const levels = Object.fromEntries(Object.entries(catalogue.levels).map(([number, level]) => [number, new Level(level)]));
const game = { levels, stock: Stock.ofEveryQuest(catalogue) };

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

async function follow(journey, event) {
  if (event.type !== "search") return journey.with(event);
  const states = await searchEverywhere(requestFor(journey.situation), { startWorker, workers: availableParallelism() });
  return journey.with({ type: "found", states });
}

function advice({ situation }) {
  const { phase, enemies, falls, candidates, expected, state, starsAreToCome, hesitates } = situation;
  const routes = state === null ? [] : planRoutes({ ...situation, hasJustArrived: starsAreToCome }, { ...game, wanted: WANTED });
  return { phase, enemies, falls, candidates, expected, state, hesitates, routes };
}

if (isMainThread) {
  let journey = Journey.at(FIRST_LEVEL, game);
  for await (const line of createInterface({ input: process.stdin })) {
    journey = await follow(journey, JSON.parse(line));
    console.log(JSON.stringify(advice(journey)));
  }
} else {
  parentPort.on("message", ({ request, range }) => parentPort.postMessage(scan(request, range)));
}
