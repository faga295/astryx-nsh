import { root } from "astro:config/server";
import { guides, loadCatalog } from "./catalog";

export { guides };
export const locales = ["zh", "en"] as const;
export type Locale = (typeof locales)[number];

export const components = loadCatalog(root);
export const pages = [...components, ...Object.values(guides)];
export type Page = (typeof pages)[number];

export const samples = ["Blank", ...components.map(({ id }) => id), "Theme"];

export function pagePath(locale: Locale, slug: string) {
  return (locale === "en" ? "en/" : "") + slug;
}
