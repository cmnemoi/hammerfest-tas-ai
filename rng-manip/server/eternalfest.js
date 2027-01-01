const HAMMERFEST = "0dc0d559-de83-4e0c-982d-fc56100dfdd5";
const MILLISECONDS_TO_ANSWER = 15_000;

/** What a player picked up in Hammerfest, as Eternalfest tells it to everybody. */
export async function itemsOf(player) {
  const address = `https://eternalfest.net/api/v1/users/${player}/profiles/${HAMMERFEST}`;
  const answered = await fetch(address, { signal: AbortSignal.timeout(MILLISECONDS_TO_ANSWER) });
  if (!answered.ok) throw new Error(`Eternalfest answered ${answered.status}`);
  return answered.text();
}
