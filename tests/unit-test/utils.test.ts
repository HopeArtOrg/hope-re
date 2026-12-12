import { describe, expect, it } from "vitest";

import { cn, parseMarkdown } from "$lib/utils";

describe("cn", () => {
  it("merges conflicting tailwind classes", () => {
    expect(cn("p-2", "p-4")).toBe("p-4");
  });

  it("ignores falsy class values", () => {
    expect(cn("text-sm", false, null, undefined, "font-medium")).toBe("text-sm font-medium");
  });
});

describe("parseMarkdown", () => {
  it("renders markdown to html", () => {
    expect(parseMarkdown("**ink**")).toContain("<strong>ink</strong>");
  });

  it("removes script tags", () => {
    expect(parseMarkdown("<script>alert(1)</script>")).not.toContain("<script>");
  });
});

it("keeps release note formatting and link text without interactive or remote content", () => {
  const html = parseMarkdown(
    [
      "## Changes",
      "- [**Studio**](https://example.com) ![pixel](https://example.com/pixel)",
      "- [local](file:///tmp/private)",
      "",
      '<img src="https://example.com"><video poster="//example.com"></video>',
      "<form><input autofocus></form><style>body{display:none}</style>",
      '<p style="background:url(//example.com)" id="x" onclick="alert()">raw</p>',
      "",
      "~~~js",
      "x < y",
      "~~~",
    ].join("\n"),
  );

  expect(html).toContain("<h2>Changes</h2>");
  expect(html).toContain("<strong>Studio</strong>");
  expect(html).toContain("<code>x &lt; y");
  expect(html).not.toMatch(/example\.com|file:|<\w+\s|<(?:a|img|form|video|style|input)\b/i);
});
