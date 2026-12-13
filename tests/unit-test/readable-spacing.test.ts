import { spawnSync } from "node:child_process";
import { mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";

import { expect, it } from "vitest";

function lintDeclaration(separator: string) {
  const directory = mkdtempSync(join(tmpdir(), "spacing-"));
  const config = join(directory, ".oxlintrc.json");
  const specifier = resolve("tools/oxlint/anti-slop/index.ts");
  const file = join(directory, "app.d.ts");

  try {
    writeFileSync(
      config,
      JSON.stringify({
        jsPlugins: [{ name: "anti-slop", specifier }],
        rules: { "anti-slop/require-readable-spacing": "error" },
      }),
    );
    writeFileSync(file, `declare global {\n  namespace App {}\n}${separator}export {};\n`);

    const result = spawnSync(
      process.execPath,
      [resolve("node_modules/oxlint/bin/oxlint"), "-c", config, file],
      { cwd: directory, encoding: "utf8" },
    );

    return { status: result.status, output: result.stdout + result.stderr };
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

it("accepts a blank line after a global declaration", () => {
  const result = lintDeclaration("\n\n");

  expect(result.status, result.output).toBe(0);
});

it("requires a blank line after a global declaration", () => {
  const result = lintDeclaration("\n");

  expect(result.status, result.output).toBe(1);
  expect(result.output).toContain("anti-slop(require-readable-spacing)");
  expect(result.output).not.toContain("Error running JS plugin");
});
