/** Puts together the guide, the browser and the page. */
import { BrowserMemory } from "../adapters/browser_memory.js";
import { searchInTheBackground } from "../adapters/browser_search.js";
import { ProfilesOfTheServer } from "../adapters/profiles_of_the_server.js";
import { Guide } from "../application/guide.js";
import { ProfileReader } from "../application/profile_reader.js";
import catalogue from "../domain/catalogue.js";
import { levelsOf } from "../domain/level.js";
import { Screen } from "./screen.js";

const guide = new Guide({
  levels: levelsOf(catalogue),
  memory: new BrowserMemory(() => localStorage),
  searchForTheDice: searchInTheBackground,
});
const reader = new ProfileReader({ guide, profiles: new ProfilesOfTheServer((address) => fetch(address)) });
const screen = new Screen({ guide, reader });

function begin(kept) {
  guide.resume(kept);
  screen.show();
}

/** Claude gives the game back when it changes the page under the player. */
const hot = window.claude?.hot;
hot?.snapshot?.(() => guide.snapshot);
if (hot?.ready) hot.ready(begin);
else begin(hot?.data);
