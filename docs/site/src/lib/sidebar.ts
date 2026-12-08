function normalize(value: string) {
  return value.toLowerCase().replace(/[\s_-]+/g, "");
}

export function initSidebar() {
  const aside = document.querySelector<HTMLElement>(".layout > aside");
  const nav = document.querySelector<HTMLElement>("#nav");
  if (!aside || !nav) return;

  const search = aside.querySelector<HTMLInputElement>("#nav-search");
  const empty = aside.querySelector<HTMLElement>("#nav-empty");
  const toggle = aside.querySelector<HTMLButtonElement>("#nav-toggle");
  const panel = aside.querySelector<HTMLElement>("#nav-panel");

  const componentItems = Array.from(nav.querySelectorAll<HTMLAnchorElement>("[data-nav-component]"));
  const groups = Array.from(nav.querySelectorAll<HTMLDetailsElement>("details.nav-group"));
  const allResultLinks = Array.from(
    nav.querySelectorAll<HTMLAnchorElement>("[data-nav-component], [data-nav-child]"),
  );
  const savedOpen = new Map<HTMLDetailsElement, boolean>();
  let filtering = false;
  let activeIndex = -1;

  const clearActiveResult = () => {
    activeIndex = -1;
    for (const link of allResultLinks) {
      delete link.dataset.navActive;
    }
  };

  const getVisibleResults = () =>
    allResultLinks.filter((link) => {
      if (link.hidden) return false;
      const parentGroup = link.closest<HTMLDetailsElement>("details.nav-group");
      return !parentGroup || !parentGroup.hidden;
    });

  const setActiveResult = (results: HTMLAnchorElement[], nextIndex: number) => {
    for (const link of allResultLinks) {
      delete link.dataset.navActive;
    }
    if (results.length === 0 || nextIndex < 0 || nextIndex >= results.length) {
      activeIndex = -1;
      return;
    }
    activeIndex = nextIndex;
    const current = results[activeIndex];
    current.dataset.navActive = "true";
    current.scrollIntoView({ block: "nearest" });
  };

  if (search) {
    const applyFilter = () => {
      const raw = search.value.trim();
      const query = normalize(raw);
      clearActiveResult();

      if (!query) {
        for (const item of componentItems) item.hidden = false;
        for (const group of groups) {
          group.hidden = false;
          for (const child of group.querySelectorAll<HTMLElement>("[data-nav-child]")) {
            child.hidden = false;
          }
          if (filtering && savedOpen.has(group)) {
            group.open = savedOpen.get(group) ?? false;
          }
        }
        savedOpen.clear();
        filtering = false;
        if (empty) empty.hidden = true;
        return;
      }

      if (!filtering) {
        savedOpen.clear();
        for (const group of groups) savedOpen.set(group, group.open);
        filtering = true;
      }

      let matches = 0;

      for (const item of componentItems) {
        const hit = normalize(item.dataset.navSearch ?? item.textContent ?? "").includes(query);
        item.hidden = !hit;
        if (hit) matches += 1;
      }

      for (const group of groups) {
        const groupLabel = normalize(group.dataset.groupLabel ?? "");
        const groupMatches = groupLabel.includes(query);
        const children = Array.from(group.querySelectorAll<HTMLElement>("[data-nav-child]"));
        let childMatches = 0;

        for (const child of children) {
          const hit =
            groupMatches ||
            normalize(child.dataset.navSearch ?? child.textContent ?? "").includes(query);
          child.hidden = !hit;
          if (hit) childMatches += 1;
        }

        const visible = childMatches > 0;
        group.hidden = !visible;
        if (visible) {
          group.open = true;
          matches += childMatches;
        }
      }

      if (empty) empty.hidden = matches > 0;
    };

    search.addEventListener("input", applyFilter);
    search.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && search.value) {
        search.value = "";
        applyFilter();
        event.stopPropagation();
        return;
      }

      if (!search.value.trim()) return;

      if (event.key === "ArrowDown") {
        const results = getVisibleResults();
        if (results.length === 0) return;
        event.preventDefault();
        setActiveResult(results, (activeIndex + 1) % results.length);
      } else if (event.key === "ArrowUp") {
        const results = getVisibleResults();
        if (results.length === 0) return;
        event.preventDefault();
        setActiveResult(results, activeIndex <= 0 ? results.length - 1 : activeIndex - 1);
      } else if (event.key === "Enter") {
        const results = getVisibleResults();
        if (results.length === 0) return;
        event.preventDefault();
        const target =
          activeIndex >= 0 && activeIndex < results.length ? results[activeIndex] : results[0];
        location.assign(target.href);
      }
    });
  }

  if (toggle && panel) {
    const setOpen = (open: boolean) => {
      toggle.setAttribute("aria-expanded", String(open));
      panel.dataset.open = open ? "true" : "false";
    };
    setOpen(false);
    toggle.addEventListener("click", () => {
      setOpen(toggle.getAttribute("aria-expanded") !== "true");
    });
    panel.addEventListener("keydown", (event) => {
      if (event.key === "Escape" && toggle.getAttribute("aria-expanded") === "true") {
        setOpen(false);
        toggle.focus();
      }
    });
  }

  // Keep the active item inside the desktop sidebar viewport without scrolling the page.
  const active = nav.querySelector<HTMLElement>('a[aria-current="page"]');
  if (active && aside.scrollHeight > aside.clientHeight) {
    const activeRect = active.getBoundingClientRect();
    const asideRect = aside.getBoundingClientRect();
    if (activeRect.top < asideRect.top + 56 || activeRect.bottom > asideRect.bottom - 16) {
      const offset = activeRect.top - asideRect.top - aside.clientHeight / 3;
      aside.scrollTop += offset;
    }
  }
}
