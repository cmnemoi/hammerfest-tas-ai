import { NUMBER_OF_STATES } from "../domain/dice.js";

const SLICES = 64;

/**
 * Shares the search between workers. `startWorker` gives one that answers `ask({ request, range })` with pairs of a state
 * and its weight.
 */
export async function searchEverywhere(request, { startWorker, workers, tellProgress = () => {} }) {
  const crew = Array.from({ length: workers }, startWorker);
  const size = NUMBER_OF_STATES / SLICES;
  const ranges = Array.from({ length: SLICES }, (_, slice) => ({ from: Math.max(1, slice * size), to: (slice + 1) * size }));
  const found = [];
  let finished = 0;
  const work = async (worker) => {
    while (ranges.length > 0) {
      found.push(...(await worker.ask({ request, range: ranges.shift() })));
      finished++;
      tellProgress(finished / SLICES);
    }
  };
  try {
    await Promise.all(crew.map(work));
  } finally {
    for (const worker of crew) worker.stop();
  }
  return found;
}
