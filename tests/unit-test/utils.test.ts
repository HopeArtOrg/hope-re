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
