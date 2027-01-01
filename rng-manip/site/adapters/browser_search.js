import { searchEverywhere } from "../application/pool.js";

const MOST_WORKERS = 8;
const WORKERS_WHEN_NOBODY_KNOWS = 2;

/** Searches in the background of the browser, so that the player can go on. */
export function searchInTheBackground(request, { tellProgress }) {
  const workers = Math.min(MOST_WORKERS, navigator.hardwareConcurrency || WORKERS_WHEN_NOBODY_KNOWS);
  return searchEverywhere(request, { startWorker, workers, tellProgress });
}

function startWorker() {
  const worker = new Worker(new URL("worker.js", import.meta.url), { type: "module" });
  return {
    ask: (order) =>
      new Promise((resolve, reject) => {
        worker.onmessage = ({ data: states }) => resolve(states);
        worker.onerror = reject;
        worker.postMessage(order);
      }),
    stop: () => worker.terminate(),
  };
}
