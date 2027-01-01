import { itemsIn } from "../application/profile.js";

/**
 * Eternalfest does not let the page of another site read its answers. So the page asks the server that it comes from,
 * which asks Eternalfest. Without such a server, no link can be followed.
 */
export class ProfilesOfTheServer {
  #fetch;

  constructor(fetch) {
    this.#fetch = fetch;
  }

  async itemsOf(player) {
    try {
      const answered = await this.#fetch(`profile/${player}`);
      return answered.ok ? itemsIn(await answered.text()) : null;
    } catch {
      return null;
    }
  }
}
