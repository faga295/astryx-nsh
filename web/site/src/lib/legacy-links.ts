import { pagePath, pages, type Locale } from "./navigation";

export function redirectLegacyLink() {
  const root = new URL(document.baseURI);
  const current = new URL(location.href);
  const entry = current.pathname.slice(root.pathname.length);
  const isHome = entry === "" || entry === "index.html";
  const isPlayground = entry === "playground/" || entry === "playground/index.html";
  if (!isHome && !isPlayground) return false;

  const { searchParams } = current;
  if (!searchParams.has("lang") && !(isHome && searchParams.has("page"))) return false;

  const locale: Locale = searchParams.get("lang") === "en" ? "en" : "zh";
  const legacyPage = searchParams.get("page");
  const requested = legacyPage === "Checkbox" ? "CheckboxInput" : legacyPage;
  const page = isPlayground ? "playground" : pages.find((page) => page === requested) ?? "Button";
  const target = new URL(pagePath(locale, page), root);
  searchParams.delete("lang");
  if (isHome) searchParams.delete("page");
  target.search = current.search;
  target.hash = current.hash;
  location.replace(target.href);
  return true;
}
