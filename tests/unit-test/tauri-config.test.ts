import { describe, expect, it } from "vitest";

import config from "../../src-tauri/tauri.conf.json";

const ipc = "'self' ipc: http://ipc.localhost https://ipc.localhost";

describe("Tauri content security policy", () => {
  it("limits bundled code, fonts, previews and IPC to the sources used by the app", () => {
    expect(config.app.security.csp).toEqual({
      "default-src": "'none'",
      "base-uri": "'none'",
      "form-action": "'none'",
      "script-src": "'self'",
      "style-src": "'self' 'unsafe-inline'",
      "font-src": "'self'",
      "img-src": "'self' data: blob:",
      "connect-src": ipc,
    });
    expect(config.app.security).not.toHaveProperty("dangerousDisableAssetCspModification");
  });

  it("keeps the Vite bootstrap and hot reload permissions in development", () => {
    const devUrl = new URL(config.build.devUrl);

    expect(config.app.security).toHaveProperty("devCsp", {
      ...config.app.security.csp,
      "script-src": "'self' 'unsafe-inline'",
      "connect-src": `${ipc} ws://${devUrl.host}`,
    });
  });
});
