import { defineConfig } from "@x18n/core";

export default defineConfig({
  sourceLocale: "en",
  resources: [
    {
      pattern: "src/lib/i18n/locales/{locale}.json",
    },
  ],
  usage: {
    calls: [{ callee: "t", key: 0 }],
  },
  ignoreKeys: ["app_name", "main_activity_title", "missing.key"],
});
