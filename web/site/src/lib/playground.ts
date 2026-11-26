import { containModalFocus } from "./modal-focus";
import { samples } from "./navigation";

type CompiledModule = { code: string } | { error: string };

interface Player {
  compile(source: string, name: string): CompiledModule;
  runModule(entry: string, options: { imports: Record<string, string> }): Promise<void>;
  setDark(dark: boolean): void;
}

interface PlayerModule {
  createPlayer(container: HTMLElement, options: {
    wasm: string;
    dark: boolean;
    overlay: boolean;
    onError(message: string): void;
  }): Promise<Player>;
}

function currentAppearanceIsDark() {
  return document.documentElement.dataset.mode === "dark";
}

async function loadSource(path: string) {
  const response = await fetch(new URL(path, document.baseURI));
  if (!response.ok) throw new Error(`${path} · ${response.status}`);
  return response.text();
}

function compileModule(player: Player, source: string, name: string) {
  const result = player.compile(source, name);
  if ("error" in result) throw new Error(result.error);
  return URL.createObjectURL(new Blob([result.code], { type: "text/javascript" }));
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
  if (!source || !stage || !run || !reset || !error || !status || !language) return;

  const params = new URLSearchParams(location.search);
  const requested = params.get("sample");
  const sample = samples.find((name) => name === (requested === "Checkbox" ? "CheckboxInput" : requested)) ?? "Blank";
  const page = workbench.dataset.page;
  const draftPath = new URL(picker ? "playground/" : "./", document.baseURI).pathname;
  const draftKey = `editor-draft:${draftPath}:${page}:${picker ? sample : page}`;

  const showError = (message: string) => {
    error.hidden = !message;
    error.textContent = message;
    if (message) status.value = workbench.dataset.failed ?? "";
  };

  try {
    if (picker) {
      const url = new URL(language.href);
      if (sample !== "Blank") url.searchParams.set("sample", sample);
      language.href = url.href;
    }

    const initial = picker && sample !== "Blank" ? await loadSource(`samples/${sample}.tsx`) : source.defaultValue;
    source.value = sessionStorage.getItem(draftKey) ?? initial;
    sessionStorage.removeItem(draftKey);
    source.readOnly = false;

    const saveDraft = () => {
      if (source.value !== initial) sessionStorage.setItem(draftKey, source.value);
    };
    language.addEventListener("click", saveDraft);
    if (picker) {
      picker.value = sample;
      picker.disabled = false;
      picker.addEventListener("change", () => {
        saveDraft();
        const url = new URL(location.href);
        url.searchParams.set("sample", picker.value);
        location.assign(url.href);
      });
    }

    const runtime = new URL("runtime/nsh.js", document.baseURI);
    const { createPlayer }: PlayerModule = await import(/* @vite-ignore */ runtime.href);
    const player = await createPlayer(stage, {
      wasm: new URL("runtime/playground.wasm", document.baseURI).href,
      dark: currentAppearanceIsDark(),
      overlay: false,
      onError: showError,
    });
    const updateAppearance = () => player.setDark(currentAppearanceIsDark());
    window.addEventListener("astryx-appearance-change", updateAppearance);
    updateAppearance();
    containModalFocus(stage);

    const facade = compileModule(player, await loadSource("runtime/astryx-nsh.tsx"), "astryx-nsh.tsx");
    const imports = { "astryx-nsh": facade };
    window.addEventListener("pagehide", (event) => {
      if (!event.persisted) URL.revokeObjectURL(facade);
    });

    const compile = async () => {
      run.disabled = reset.disabled = true;
      showError("");
      status.value = workbench.dataset.running ?? "";
      try {
        const entry = compileModule(player, source.value, "App.tsx");
        try {
          await player.runModule(entry, { imports });
        } finally {
          URL.revokeObjectURL(entry);
        }
        if (error.hidden) status.value = workbench.dataset.ready ?? "";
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
    await compile();
  } catch (err) {
    showError(err instanceof Error ? err.message : String(err));
  }
}
