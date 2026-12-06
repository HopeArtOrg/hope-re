import type { ClassValue } from "clsx";

import { clsx } from "clsx";
import DOMPurify from "dompurify";
import { marked } from "marked";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

export function parseMarkdown(input: string): string {
  const html = marked.parse(input, { async: false });

  return DOMPurify.sanitize(html, { USE_PROFILES: { html: true } });
}

export type WithoutChild<T> = T extends { child?: unknown } ? Omit<T, "child"> : T;

export type WithoutChildren<T> = T extends { children?: unknown } ? Omit<T, "children"> : T;

export type WithoutChildrenOrChild<T> = WithoutChildren<WithoutChild<T>>;

export type WithElementRef<T, U extends HTMLElement = HTMLElement> = T & { ref?: U | null };
