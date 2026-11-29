export function redirectLegacyLink() {
  const root = new URL(document.baseURI);
  const current = new URL(location.href);
  const entry = current.pathname.slice(root.pathname.length);
  const isHome = entry === "" || entry === "index.html";
  const isPlayground = entry === "playground/" || entry === "playground/index.html";
  if (!isHome && !isPlayground) return false;

  const { searchParams } = current;
  if (!searchParams.has("lang") && !(isHome && searchParams.has("page"))) return false;

  const prefix = searchParams.get("lang") === "en" ? "en/" : "";
  const oldPage = searchParams.get("page");
  const requested = oldPage === "Checkbox" ? "CheckboxInput" : oldPage;
  const links = document.querySelectorAll<HTMLAnchorElement>("#nav [data-page]");
  const page = Array.from(links).find((link) => link.dataset.page === requested);
  const slug = isPlayground ? "playground/" : page?.dataset.slug ?? "";
  const target = new URL(prefix + slug, root);
  searchParams.delete("lang");
  if (isHome) searchParams.delete("page");
  target.search = current.search;
  target.hash = current.hash;
  location.replace(target.href);
  return true;
}
