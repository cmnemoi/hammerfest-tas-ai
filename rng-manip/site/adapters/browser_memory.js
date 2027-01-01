/** From the first name of the tool: another key would lose the quests of the players. */
const SAVED_GAME = "coeff-5-coach";

/** Keeps the game in the browser. The tool also works where nothing can be kept. */
export class BrowserMemory {
  #storage;

  constructor(storage) {
    this.#storage = storage;
  }

  read() {
    try {
      return JSON.parse(this.#storage().getItem(SAVED_GAME));
    } catch {
      return null;
    }
  }

  write(game) {
    try {
      this.#storage().setItem(SAVED_GAME, JSON.stringify(game));
    } catch {
      // Nothing is kept.
    }
  }
}
