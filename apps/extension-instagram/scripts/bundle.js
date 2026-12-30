// Builds the extension into dist/<mode>. The content script needs its own
// build, because Chrome loads it as a classic script without imports.
import { rm } from "node:fs/promises";
import { parseArgs } from "node:util";

import { build } from "vite";

const { values } = parseArgs({ options: { mode: { type: "string", default: "production" } } });

await rm(`dist/${values.mode}`, { recursive: true, force: true });
await build({ mode: values.mode, configFile: "vite.config.ts" });
await build({ mode: values.mode, configFile: "vite.content.config.ts" });
