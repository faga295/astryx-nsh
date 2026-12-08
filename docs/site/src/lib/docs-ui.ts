async function writeClipboard(text: string): Promise<boolean> {
  if (!navigator.clipboard?.writeText) return false;
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

function initCopyButtons() {
  const timers = new WeakMap<HTMLButtonElement, number>();

  document.addEventListener("click", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const button = target.closest<HTMLButtonElement>("button.copy-btn");
    if (!button) return;

    let text = button.dataset.copyText ?? "";
    const selector = button.dataset.copyTarget;
    if (selector) {
      const el = document.querySelector(selector);
      if (el instanceof HTMLTextAreaElement || el instanceof HTMLInputElement) {
        text = el.value;
      } else if (el) {
        text = el.textContent ?? "";
      }
    }

    if (!text) return;
    void writeClipboard(text).then((ok) => {
      if (!ok) return;
      const label = button.querySelector<HTMLElement>(".copy-btn-label");
      const copiedLabel = button.dataset.copiedLabel ?? "Copied";
      const defaultLabel = button.dataset.copyLabel ?? "Copy";
      button.dataset.copied = "true";
      if (label) label.textContent = copiedLabel;

      const prev = timers.get(button);
      if (prev) window.clearTimeout(prev);
      timers.set(
        button,
        window.setTimeout(() => {
          delete button.dataset.copied;
          if (label) label.textContent = defaultLabel;
          timers.delete(button);
        }, 1800),
      );
    });
  });
}

function setPreviewCodeOpen(open: boolean) {
  const toggle = document.querySelector<HTMLButtonElement>("#toggle-code");
  const drawer = document.querySelector<HTMLElement>("#preview-code");
  if (!toggle || !drawer) return;
  const label = toggle.querySelector<HTMLElement>(".toggle-code-label");
  const showLabel = toggle.dataset.showLabel ?? "Show code";
  const hideLabel = toggle.dataset.hideLabel ?? "Hide code";
  drawer.hidden = !open;
  toggle.setAttribute("aria-expanded", String(open));
  if (label) label.textContent = open ? hideLabel : showLabel;
}

function initCodeToggle() {
  const toggle = document.querySelector<HTMLButtonElement>("#toggle-code");
  const drawer = document.querySelector<HTMLElement>("#preview-code");
  if (!toggle || !drawer) return;

  toggle.addEventListener("click", () => {
    setPreviewCodeOpen(drawer.hidden);
  });
}

function initCodeLangSwitcher() {
  const sync = (lang: "tsx" | "rust") => {
    document.documentElement.dataset.codeLang = lang;
    for (const button of document.querySelectorAll<HTMLButtonElement>("[data-set-code-lang]")) {
      const active = button.dataset.setCodeLang === lang;
      button.setAttribute("aria-pressed", String(active));
      if (button.getAttribute("role") === "tab") {
        button.setAttribute("aria-selected", String(active));
      }
    }
  };

  const initial: "tsx" | "rust" =
    document.documentElement.dataset.codeLang === "rust" ? "rust" : "tsx";
  sync(initial);

  document.addEventListener("click", (event) => {
    const target = event.target;
    if (!(target instanceof Element)) return;
    const button = target.closest<HTMLButtonElement>("button[data-set-code-lang]");
    if (!button) return;

    const next: "tsx" | "rust" = button.dataset.setCodeLang === "rust" ? "rust" : "tsx";
    try {
      localStorage.setItem("code-lang", next);
    } catch {}
    sync(next);

    if (next === "rust" && button.closest(".import-bar")) {
      setPreviewCodeOpen(true);
    }
  });
}

function initPlatformShortcuts() {
  const isMac = /mac|iphone|ipad|ipod/i.test(navigator.userAgent);
  if (isMac) return;
  for (const el of document.querySelectorAll<HTMLElement>(".nav-search-kbd")) {
    el.textContent = "Ctrl K";
  }
  for (const el of document.querySelectorAll<HTMLElement>(".run-kbd")) {
    el.textContent = "Ctrl↵";
  }
}

function initSearchShortcut() {
  const focusSearch = () => {
    const search = document.querySelector<HTMLInputElement>("#nav-search");
    if (!search) return;
    const toggle = document.querySelector<HTMLButtonElement>("#nav-toggle");
    const panel = document.querySelector<HTMLElement>("#nav-panel");
    if (toggle && panel && panel.dataset.open === "false") {
      toggle.setAttribute("aria-expanded", "true");
      panel.dataset.open = "true";
    }
    search.focus();
    search.select();
  };

  document.addEventListener("keydown", (event) => {
    if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === "k") {
      const active = document.activeElement;
      if (
        active instanceof HTMLInputElement ||
        active instanceof HTMLTextAreaElement ||
        active instanceof HTMLSelectElement ||
        (active instanceof HTMLElement && active.isContentEditable)
      ) {
        return;
      }
      event.preventDefault();
      focusSearch();
    }
  });
}

function initTocScrollSpy() {
  const links = Array.from(document.querySelectorAll<HTMLAnchorElement>("[data-toc-link]"));
  if (links.length === 0) return;

  const linkById = new Map<string, HTMLAnchorElement>();
  const headings: HTMLElement[] = [];

  for (const link of links) {
    const id = link.dataset.tocLink;
    if (!id) continue;
    const el = document.getElementById(id);
    if (!el) continue;
    linkById.set(id, link);
    headings.push(el);
  }
  if (headings.length === 0) return;

  let activeId = headings[0].id;
  const setActive = (id: string) => {
    activeId = id;
    for (const [key, link] of linkById) {
      if (key === id) link.setAttribute("aria-current", "location");
      else link.removeAttribute("aria-current");
    }
  };
  setActive(activeId);

  if (typeof IntersectionObserver === "undefined") return;
  const visible = new Set<string>();
  const observer = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) visible.add(entry.target.id);
        else visible.delete(entry.target.id);
      }
      const firstVisible = headings.find((h) => visible.has(h.id));
      if (firstVisible) {
        setActive(firstVisible.id);
      } else {
        let best = headings[0];
        for (const h of headings) {
          if (h.getBoundingClientRect().top <= 120) best = h;
        }
        setActive(best.id);
      }
    },
    { rootMargin: "-72px 0px -65% 0px", threshold: 0 },
  );

  for (const heading of headings) observer.observe(heading);
}

function initOverviewFilter() {
  const input = document.querySelector<HTMLInputElement>("#overview-filter");
  if (!input) return;
  const sections = Array.from(document.querySelectorAll<HTMLElement>("[data-overview-section]"));
  const empty = document.querySelector<HTMLElement>("#overview-empty");

  const apply = () => {
    const q = input.value.trim().toLowerCase();
    let total = 0;
    for (const section of sections) {
      const cards = Array.from(section.querySelectorAll<HTMLElement>("[data-overview-card]"));
      let visibleInSection = 0;
      for (const card of cards) {
        const hay = (card.dataset.overviewQuery ?? card.textContent ?? "").toLowerCase();
        const hit = !q || hay.includes(q);
        card.hidden = !hit;
        if (hit) visibleInSection += 1;
      }
      section.hidden = visibleInSection === 0;
      total += visibleInSection;
    }
    if (empty) empty.hidden = total > 0;
  };

  input.addEventListener("input", apply);
  input.addEventListener("keydown", (event) => {
    if (event.key === "Escape" && input.value) {
      input.value = "";
      apply();
    }
  });
}

export function initDocsUi() {
  initCopyButtons();
  initCodeToggle();
  initCodeLangSwitcher();
  initPlatformShortcuts();
  initSearchShortcut();
  initTocScrollSpy();
  initOverviewFilter();
}
