import { itemsOf } from "./eternalfest.js";
import { serverWith } from "./server.js";

/** Only this computer, unless HOST says otherwise. */
const host = process.env.HOST ?? "127.0.0.1";
const port = Number(process.env.PORT ?? 8000);

const server = serverWith({ itemsOf });
server.listen(port, host, () => console.log(`http://${host}:${port}`));
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => server.close(() => process.exit(0)));
