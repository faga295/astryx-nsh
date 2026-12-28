import { containModalFocus } from "./modal-focus";

interface SideModuleEntry {
  url: string;
  needs?: string[];
  onDemand?: boolean;
  gate?: string;
}

interface PlayerManifest {
  id?: string;
  wasm: string;
  glue?: string;
  code: string;
  capabilities?: string | null;
  assets?: Record<string, string>;
  data?: Record<string, string>;
  fonts?: string[];
  chunkFonts?: Record<string, string[]>;
  chunks?: Record<string, string>;
  sides?: Record<string, SideModuleEntry>;
  chunkSides?: Record<string, string[]>;
  entrySides?: string[];
  entryChunks?: string[];
  nativeExports?: Record<string, string[]>;
  linked?: boolean;
  runtime: string;
}

interface RunModuleOptions {
  imports?: Record<string, string>;
  capabilities?: string;
  appId?: string;
  chunks?: Record<string, string>;
  nativeExports?: Record<string, string[]>;
  linked?: boolean;
  params?: unknown;
}

interface Player {
  compile?(source: string, name: string): { code: string } | { error: string };
  loadSides?(names: string[] | undefined, table: Record<string, SideModuleEntry> | undefined): Promise<unknown>;
  runModule(entry: string, options: RunModuleOptions): Promise<void>;
  setDark(dark: boolean): void;
}

interface PlayerModule {
  createPlayer(container: HTMLElement, options: {
    wasm: string;
    glue?: string;
    assets?: Record<string, string>;
    data?: Record<string, string>;
    sides?: Record<string, SideModuleEntry>;
    baseURL?: string;
    embedded?: boolean;
    history?: boolean;
    dark: boolean;
    overlay: boolean;
    onError(message: string): void;
    readAsset?(uri: string): Uint8Array | null;
    prepareChunk?(id: string): Promise<unknown>;
  }): Promise<Player>;
}

function currentAppearanceIsDark() {
  return document.documentElement.dataset.mode === "dark";
}

async function loadSample(name: string) {
  const response = await fetch(new URL(`samples/${name}.tsx`, document.baseURI));
  if (!response.ok) throw new Error(`${name}.tsx · ${response.status}`);
  return response.text();
}

export async function initPlayground() {
  const workbench = document.querySelector<HTMLElement>("#workbench");
  if (!workbench) return;

  const source = workbench.querySelector<HTMLTextAreaElement>("#source");
  const stage = workbench.querySelector<HTMLElement>("#stage");
  const run = workbench.querySelector<HTMLButtonElement>("#run");
  const reset = workbench.querySelector<HTMLButtonElement>("#reset");
  const error = workbench.querySelector<HTMLElement>("#error");
  const status = workbench.querySelector<HTMLOutputElement>("#status");
  const picker = workbench.querySelector<HTMLSelectElement>("#sample");
  const language = document.querySelector<HTMLAnchorElement>("#language");
  const page = workbench.dataset.page;
  if (!stage || !error || !status || !language) return;
  if (!source && !page) return;

  const isEditor = Boolean(source && run && reset);
  const initialBlank = source ? source.defaultValue : "";
  const requested = new URLSearchParams(location.search).get("sample");
  let sample = Array.from(picker?.options ?? []).find((option) => option.value === requested)?.value ?? "Blank";
  const draftPath = new URL(picker ? "playground/" : "./", document.baseURI).pathname;
  const makeDraftKey = (sampleName: string) =>
    `editor-draft:${draftPath}:${page}:${picker ? sampleName : page}`;
  let draftKey = makeDraftKey(sample);

  const syncLanguageHref = (sampleName: string) => {
    const url = new URL(language.href);
    if (sampleName !== "Blank") url.searchParams.set("sample", sampleName);
    else url.searchParams.delete("sample");
    language.href = url.href;
  };

  const showError = (message: string) => {
    error.hidden = !message;
    error.textContent = message;
    if (message) {
      status.value = workbench.dataset.failed ?? "";
      status.dataset.state = "failed";
    }
  };

  try {
    if (picker) {
      syncLanguageHref(sample);
    }

    if (!isEditor) {
      const playerBase = new URL("player/", document.baseURI);
      const resolveUrl = (path: string) => new URL(path, playerBase).href;
      const resolveMap = (entries?: Record<string, string>) =>
        entries
          ? Object.fromEntries(Object.entries(entries).map(([key, value]) => [key, resolveUrl(value)]))
          : undefined;

      const manifestResponse = await fetch(new URL("manifest.json", playerBase));
      if (!manifestResponse.ok) throw new Error(`player/manifest.json · ${manifestResponse.status}`);
      const app: PlayerManifest = await manifestResponse.json();

      const assets = resolveMap(app.assets);
      const data = resolveMap(app.data);
      const chunks = resolveMap(app.chunks);
      const sides = app.sides
        ? Object.fromEntries(
            Object.entries(app.sides).map(([name, entry]) => [
              name,
              { ...entry, url: resolveUrl(entry.url) },
            ]),
          )
        : undefined;

      const fonts = new Map<string, Uint8Array>();
      const fontLoads = new Map<string, Promise<unknown>>();
      const loadFont = (font: string) => {
        let load = fontLoads.get(font);
        if (!load) {
          const assetUrl = assets?.[font];
          if (!assetUrl) return Promise.resolve();
          load = fetch(assetUrl)
            .then(async (response) => {
              if (!response.ok) throw new Error(`${assetUrl} · ${response.status}`);
              fonts.set(font, new Uint8Array(await response.arrayBuffer()));
            })
            .catch((err) => {
              if (fontLoads.get(font) === load) fontLoads.delete(font);
              throw err;
            });
          fontLoads.set(font, load);
        }
        return load;
      };

      const { createPlayer }: PlayerModule = await import(/* @vite-ignore */ resolveUrl(app.runtime));
      let player!: Player;
      const [loaded] = await Promise.all([
        createPlayer(stage, {
          wasm: resolveUrl(app.wasm),
          glue: app.glue ? resolveUrl(app.glue) : undefined,
          assets,
          data,
          sides,
          baseURL: playerBase.href,
          embedded: true,
          history: false,
          dark: currentAppearanceIsDark(),
          overlay: false,
          onError: showError,
          readAsset: (uri) => fonts.get(uri.replace(/^asset:\/+/, "")) ?? null,
          prepareChunk: (id) =>
            Promise.all([
              ...(app.chunkFonts?.[id] ?? []).map(loadFont),
              player.loadSides?.(app.chunkSides?.[id], sides),
            ]),
        }),
        ...(app.fonts ?? []).map(loadFont),
        ...(app.entryChunks ?? []).flatMap((id) => (app.chunkFonts?.[id] ?? []).map(loadFont)),
      ]);
      player = loaded;
      const updateAppearance = () => player.setDark(currentAppearanceIsDark());
      window.addEventListener("astryx-appearance-change", updateAppearance);
      updateAppearance();
      containModalFocus(stage);

      await player.loadSides?.(app.entrySides, sides);
      showError("");
      await player.runModule(resolveUrl(app.code), {
        capabilities: app.capabilities ?? "",
        appId: app.id ?? "",
        chunks,
        nativeExports: app.nativeExports,
        linked: app.linked,
        params: { demo: page },
      });
      if (error.hidden) {
        status.value = workbench.dataset.ready ?? "";
        status.dataset.state = "ready";
      }
      return;
    }

    let initial = "";
    const saveDraft = () => {
      if (!source) return;
      if (source.value !== initial) sessionStorage.setItem(draftKey, source.value);
      else sessionStorage.removeItem(draftKey);
    };

    if (isEditor && source) {
      initial = picker && sample !== "Blank" ? await loadSample(sample) : initialBlank;
      source.value = sessionStorage.getItem(draftKey) ?? initial;
      sessionStorage.removeItem(draftKey);
      source.readOnly = false;
      language.addEventListener("click", saveDraft);
      if (picker) picker.value = sample;
    }

    const runtime = new URL("runtime/nsh.js", document.baseURI);
    const [{ createPlayer }, manifestResponse]: [PlayerModule, Response] = await Promise.all([
      import(/* @vite-ignore */ runtime.href),
      fetch(new URL("./imports.json", runtime)),
    ]);
    if (!manifestResponse.ok) throw new Error(`imports.json · ${manifestResponse.status}`);
    const manifest: Record<string, string> = await manifestResponse.json();
    const player = await createPlayer(stage, {
      wasm: new URL("runtime/playground.wasm", document.baseURI).href,
      dark: currentAppearanceIsDark(),
      overlay: false,
      onError: showError,
    });
    const imports = Object.fromEntries(
      Object.entries(manifest).map(([specifier, asset]) => [specifier, new URL(asset, runtime).href]),
    );
    const updateAppearance = () => player.setDark(currentAppearanceIsDark());
    window.addEventListener("astryx-appearance-change", updateAppearance);
    updateAppearance();
    containModalFocus(stage);
    if (!source || !run || !reset) return;

    const compile = async () => {
      run.disabled = reset.disabled = true;
      showError("");
      status.value = workbench.dataset.running ?? "";
      status.dataset.state = "running";
      try {
        if (!player.compile) throw new Error("Playground compiler is unavailable.");
        const compiled = player.compile(source.value, "App.tsx");
        if ("error" in compiled) {
          showError(compiled.error);
          return;
        }
        const module = new Blob([compiled.code, "\n//# sourceURL=App.tsx"], { type: "text/javascript" });
        const entry = URL.createObjectURL(module);
        try {
          await player.runModule(entry, { imports });
        } finally {
          URL.revokeObjectURL(entry);
        }
        if (error.hidden) {
          status.value = workbench.dataset.ready ?? "";
          status.dataset.state = "ready";
        }
      } catch (err) {
        showError(err instanceof Error ? err.message : String(err));
      } finally {
        run.disabled = reset.disabled = false;
      }
    };

    run.addEventListener("click", compile);
    reset.addEventListener("click", () => {
      source.value = initial;
      void compile();
    });
    source.addEventListener("keydown", (event) => {
      if ((event.metaKey || event.ctrlKey) && event.key === "Enter") {
        event.preventDefault();
        if (!run.disabled) void compile();
      }
    });

    if (picker) {
      let switchSeq = 0;
      picker.disabled = false;
      picker.addEventListener("change", async () => {
        const nextSample = picker.value;
        saveDraft();
        sample = nextSample;
        draftKey = makeDraftKey(sample);

        const url = new URL(location.href);
        if (sample !== "Blank") url.searchParams.set("sample", sample);
        else url.searchParams.delete("sample");
        history.replaceState(null, "", url.href);
        syncLanguageHref(sample);

        const seq = ++switchSeq;
        run.disabled = reset.disabled = true;
        showError("");
        status.value = workbench.dataset.running ?? "";
        status.dataset.state = "running";
        try {
          const nextInitial = sample === "Blank" ? initialBlank : await loadSample(sample);
          if (seq !== switchSeq) return;
          initial = nextInitial;
          const saved = sessionStorage.getItem(draftKey);
          source.value = saved ?? initial;
          sessionStorage.removeItem(draftKey);
          await compile();
        } catch (err) {
          if (seq !== switchSeq) return;
          showError(err instanceof Error ? err.message : String(err));
          run.disabled = reset.disabled = false;
        }
      });
    }
    await compile();
  } catch (err) {
    showError(err instanceof Error ? err.message : String(err));
  }
}
