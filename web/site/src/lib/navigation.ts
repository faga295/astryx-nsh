export const locales = ["zh", "en"] as const;
export type Locale = (typeof locales)[number];

export const components = ["Button", "Checkbox", "Dialog", "Popover", "ScrollableArea"] as const;
export type ComponentPage = (typeof components)[number];

export const guides = ["home", "theme", "playground"] as const;
export const pages = [...components, ...guides];
export type Page = (typeof pages)[number];

export const samples = ["Blank", ...components, "Theme"] as const;
export type Sample = (typeof samples)[number];

export const slugs = {
  Button: "",
  Checkbox: "checkbox/",
  Dialog: "dialog/",
  Popover: "popover/",
  ScrollableArea: "scrollable-area/",
  home: "installation/",
  theme: "theme/",
  playground: "playground/",
} satisfies Record<Page, string>;

export function pagePath(locale: Locale, page: Page) {
  return (locale === "en" ? "en/" : "") + slugs[page];
}

export function componentPage(page: Page) {
  return components.find((component) => component === page);
}
