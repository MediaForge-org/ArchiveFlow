/**
 * Builds the release artifacts into `artifacts/`. Used locally and by the CI.
 *
 * Only the files named here are copied. Every file is then searched for
 * things that must not be published.
 */
import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { cpSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import process from "node:process";

const ROOT = resolve(import.meta.dirname, "..");
const OUTPUT = join(ROOT, "artifacts");
const EXECUTABLE_SUFFIX = process.platform === "win32" ? ".exe" : "";

const FORBIDDEN_NAMES = /\.(map|pem|key|env|db|log)$|^\.env/;
const FORBIDDEN_CONTENT =
  /-----BEGIN [A-Z ]*PRIVATE KEY-----|\bgh[pousr]_[A-Za-z0-9]{36}|\bgithub_pat_\w{40}|\bAKIA[0-9A-Z]{16}\b/;

const run = (command, ...args) => execFileSync(command, args, { cwd: ROOT, stdio: "inherit" });

run("cargo", "build", "--release", "--locked", "-p", "af-desktop", "-p", "af-native-host");
run("pnpm", "build");

rmSync(OUTPUT, { recursive: true, force: true });
for (const name of ["archiveflow", "archiveflow-host"]) {
  const file = name + EXECUTABLE_SUFFIX;
  cpSync(join(ROOT, "target/release", file), join(OUTPUT, "desktop", file));
}
cpSync(
  join(ROOT, "apps/extension-instagram/dist/production"),
  join(OUTPUT, "extension-instagram"),
  { recursive: true },
);

for (const artifact of ["desktop", "extension-instagram"]) {
  const folder = join(OUTPUT, artifact);
  const checksums = readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => join(entry.parentPath, entry.name))
    .sort()
    .map((path) => {
      const name = relative(folder, path).replaceAll("\\", "/");
      const content = readFileSync(path);
      if (FORBIDDEN_NAMES.test(name) || FORBIDDEN_CONTENT.test(content.toString("latin1"))) {
        throw new Error(`${artifact}/${name} must not be published`);
      }
      return `${createHash("sha256").update(content).digest("hex")}  ${name}\n`;
    });
  // Beside the folder, so that the extension folder stays loadable.
  writeFileSync(join(OUTPUT, `${artifact}.sha256`), checksums.join(""));
  process.stdout.write(`${artifact}\n${checksums.join("")}\n`);
}
