/** Serves the page, and asks Eternalfest for the profile that the page wants. */
import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { createServer } from "node:http";
import { extname, join, normalize, sep } from "node:path";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";

const SITE = fileURLToPath(new URL("../site/", import.meta.url));
const PROFILE = /^\/profile\/([0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12})$/;
const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".svg": "image/svg+xml",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".txt": "text/plain; charset=utf-8",
};
/** The browser asks each time if a file changed, so that a new version comes at once. */
const HEADERS = { "Cache-Control": "no-cache", "X-Content-Type-Options": "nosniff" };

/** `itemsOf(player)` gives what Eternalfest answers, and throws when it does not. */
export function serverWith({ itemsOf }) {
  return createServer(async (request, response) => {
    if (!["GET", "HEAD"].includes(request.method)) return refuse(response, 405);
    const { pathname } = new URL(request.url, "http://tool");
    const player = pathname.match(PROFILE)?.[1];
    try {
      await (player ? sendTheItems(response, () => itemsOf(player)) : sendAFile(request, response, pathname));
    } catch {
      response.destroy();
    }
  });
}

async function sendTheItems(response, ask) {
  let items;
  try {
    items = await ask();
  } catch {
    return refuse(response, 502);
  }
  response.writeHead(200, { ...HEADERS, "Content-Type": "application/json" }).end(items);
}

async function sendAFile(request, response, pathname) {
  const path = pathOf(pathname);
  const file = path && (await stat(path).catch(() => null));
  if (!file?.isFile()) return refuse(response, 404);
  const headers = { ...HEADERS, "Last-Modified": file.mtime.toUTCString() };
  if (request.headers["if-modified-since"] === headers["Last-Modified"]) return response.writeHead(304, headers).end();
  response.writeHead(200, { ...headers, "Content-Type": TYPES[extname(path)] ?? "application/octet-stream", "Content-Length": file.size });
  if (request.method === "HEAD") return response.end();
  await pipeline(createReadStream(path), response);
}

/** Null outside of the page. */
function pathOf(pathname) {
  let asked;
  try {
    asked = decodeURIComponent(pathname);
  } catch {
    return null;
  }
  if (asked.includes("\0")) return null;
  const path = normalize(join(SITE, asked.endsWith("/") ? `${asked}index.html` : asked));
  return path.startsWith(SITE.endsWith(sep) ? SITE : SITE + sep) ? path : null;
}

function refuse(response, status) {
  response.writeHead(status, HEADERS).end();
}
