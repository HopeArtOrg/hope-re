import { fireEvent, render } from "@testing-library/svelte";
import { expect, it, vi } from "vitest";

import BaseImage from "$lib/components/main/image-placeholders/base-image.svelte";

const error = vi.hoisted(() => vi.fn());

vi.mock("svelte-sonner", () => ({ toast: { error } }));

it("rejects oversized images before triggering upload with a translated reason", async () => {
  const onUpload = vi.fn();
  const { container } = render(BaseImage, { label: "Art", onUpload });
  const file = new File(["a"], "large.png", { type: "image/png" });

  Object.defineProperty(file, "size", { value: 1024 ** 3 });
  const input = container.querySelector("input");

  expect(input).toBeInstanceOf(HTMLInputElement);

  if (!input) throw new Error("Missing image input");

  await fireEvent.change(input, { target: { files: [file] } });
  expect(error).toHaveBeenCalledWith("large.png: Choose an image of 64 MiB or less.");
  expect(onUpload).not.toHaveBeenCalled();
});

it("prevents default navigation on another drop while a file is loading", async () => {
  const pending = Promise.withResolvers<void>();
  const onUpload = vi.fn(() => pending.promise);
  const { container } = render(BaseImage, { label: "Art", onUpload });
  const label = container.querySelector("label");

  if (!label) throw new Error("Missing drop target");

  const file = new File(["art"], "art.png", { type: "image/png" });
  await fireEvent.drop(label, { dataTransfer: { files: [file] } });
  const drop = new Event("drop", { bubbles: true, cancelable: true });
  await fireEvent(label, drop);
  pending.resolve();
  expect(drop.defaultPrevented).toBe(true);
  expect(onUpload).toHaveBeenCalledOnce();
});
