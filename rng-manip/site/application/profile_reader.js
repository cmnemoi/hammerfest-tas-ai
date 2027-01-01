import { questsMissingWith } from "../domain/quests.js";
import { itemsIn, playerIn } from "./profile.js";

/**
 * Finds the quests in what the player gives: their page, what the API answers, or a link.
 * `profiles.itemsOf(player)` follows a link, and gives null when it cannot.
 */
export class ProfileReader {
  #guide;
  #profiles;
  /** Why the last text told no quest, with the `player` of its link, if there is one. */
  trouble = null;

  constructor({ guide, profiles }) {
    this.#guide = guide;
    this.#profiles = profiles;
  }

  async read(text) {
    if (text.trim() === "") return;
    const player = playerIn(text);
    const items = itemsIn(text) ?? (player ? await this.#profiles.itemsOf(player) : null);
    this.trouble = items ? null : { player };
    this.#guide.learnQuests(items ? questsMissingWith(items) : null);
  }

  forget() {
    this.trouble = null;
    this.#guide.learnQuests(null);
  }
}
