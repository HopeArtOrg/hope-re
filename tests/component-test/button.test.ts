import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";

import ButtonHarness from "./button-harness.svelte";

describe("Button", () => {
  it("renders its children", () => {
    render(ButtonHarness);

    expect(screen.getByRole("button", { name: "Apply Ink" })).toBeInTheDocument();
  });

  it("forwards clicks", async () => {
    const user = userEvent.setup();

    render(ButtonHarness);
    await user.click(screen.getByRole("button", { name: "Apply Ink" }));

    expect(screen.getByTestId("count")).toHaveTextContent("1");
  });
});
