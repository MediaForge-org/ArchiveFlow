import { type ChildProcess, spawn } from "node:child_process";
import { once } from "node:events";
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";

import { HOST_NAME } from "@archiveflow/protocol";

import { EXTENSION_ID, expect, expectStatus, test } from "./browser";

const TARGET = resolve(import.meta.dirname, "../../../target/debug");

/** The companion server of the desktop app without its window. */
class App {
  output = "";

  private constructor(private readonly process: ChildProcess) {
    process.stdout?.on("data", (data: Buffer) => (this.output += data.toString()));
  }

  static async start(home: string): Promise<App> {
    const app = new App(
      spawn(join(TARGET, "examples/server"), {
        env: { ...process.env, XDG_DATA_HOME: home },
        stdio: ["ignore", "pipe", "inherit"],
      }),
    );
    await expect.poll(() => app.output).toContain("ready");
    return app;
  }

  async stop(): Promise<void> {
    if (this.process.exitCode === null && this.process.kill("SIGKILL")) {
      await once(this.process, "exit");
    }
  }
}

test("connects to the app and reconnects after its restart", async ({ home, profile, context }) => {
  // Chromium also looks for native hosts in its profile folder.
  const hosts = join(profile, "NativeMessagingHosts");
  await mkdir(hosts, { recursive: true });
  await writeFile(
    join(hosts, `${HOST_NAME}.json`),
    JSON.stringify({
      name: HOST_NAME,
      description: "test",
      path: join(TARGET, "archiveflow-host"),
      type: "stdio",
      allowed_origins: [`chrome-extension://${EXTENSION_ID}/`],
    }),
  );
  const status = await context.newPage();
  await expectStatus(status, /Nicht gestartet/);

  let app = await App.start(home);
  try {
    await expectStatus(status, "Verbunden (Version 0.0.0-test)");
    expect(app.output).toContain('source_id: "instagram"');

    await app.stop();
    await expectStatus(status, /Nicht gestartet/);

    app = await App.start(home);
    await expectStatus(status, "Verbunden (Version 0.0.0-test)");

    // Closing the browser must not leave a connection behind.
    await context.close();
    await expect.poll(() => app.output).toContain("Disconnected");
  } finally {
    await app.stop();
  }
});
