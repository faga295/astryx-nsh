// Use the editor's Native Shell compiler to lower TSX before bundling package entries from nsh.json.
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { basename, dirname, extname, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const runtime = process.argv[2];
if (!runtime) throw new Error("Expected the playground runtime directory");
const samplesDir = process.argv[3];
const root = fileURLToPath(new URL("../../", import.meta.url));
const manifest = JSON.parse(readFileSync(resolve(root, "nsh.json"), "utf8"));
const packageExports = manifest.exports ?? {};

const module = await WebAssembly.compile(await Bun.file(resolve(runtime, "playground.wasm")).arrayBuffer());
const imports = {};
for (const { module: namespace, name } of WebAssembly.Module.imports(module)) {
  (imports[namespace] ??= {})[name] = () => {
    throw new Error(`Unexpected compiler host call ${namespace}.${name}`);
  };
}
const { exports: wasm } = await WebAssembly.instantiate(module, imports);
for (const name of Object.keys(wasm)) {
  if (/^nsh_(part|ui_set)_/.test(name)) wasm[name]();
}

const encoder = new TextEncoder();
const decoder = new TextDecoder();
function compile(path, virtualName = path) {
  const buffers = [encoder.encode(virtualName), readFileSync(path)].map(bytes => {
    const ptr = wasm.nsh_alloc(bytes.length);
    new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
    return [ptr, bytes.length];
  });
  try {
    const ok = wasm.nsh_compile(...buffers.flat());
    const output = new Uint8Array(wasm.memory.buffer, wasm.nsh_compiled_ptr(), wasm.nsh_compiled_len());
    const code = decoder.decode(output);
    if (!ok) throw new Error(code);
    return code;
  } finally {
    for (const [ptr, len] of buffers) wasm.nsh_dealloc(ptr, len);
  }
}

function assetNameForEntry(source, usedNames) {
  if (source === "src/index.ts") return "package.js";
  const stem = basename(source, extname(source));
  const candidate = stem === "index" ? basename(dirname(source)) : stem;
  let asset = `${candidate}.js`;
  if (usedNames.has(asset)) {
    const slug = relative("src", source).replace(/\.[^.]+$/, "").replace(/[\\/]+/g, "-");
    asset = `${slug}.js`;
  }
  usedNames.add(asset);
  return asset;
}

const assetByEntry = new Map();
const usedAssets = new Set(["package.js", "nsh.js"]);
for (const source of Object.values(packageExports)) {
  if (!assetByEntry.has(source)) {
    assetByEntry.set(source, assetNameForEntry(source, usedAssets));
  }
}

for (const [entry, asset] of assetByEntry) {
  const result = await Bun.build({
    entrypoints: [resolve(root, entry)],
    outdir: runtime,
    naming: asset,
    format: "esm",
    target: "browser",
    external: ["nsh", "nsh:*", "nsh/*", "astryx-nsh/*"],
    plugins: [{
      name: "Native Shell TSX",
      setup(build) {
        build.onLoad({ filter: /\.tsx?$/ }, ({ path }) => ({
          contents: compile(path),
          loader: "js",
        }));
      },
    }],
  });
  if (!result.success) throw new AggregateError(result.logs, `Could not bundle ${entry}`);
}

const importMap = Object.fromEntries(
  Object.entries(packageExports).map(([specifier, source]) => [
    specifier,
    `./${assetByEntry.get(source)}`,
  ]),
);
writeFileSync(resolve(runtime, "imports.json"), JSON.stringify(importMap, null, 2) + "\n");

if (samplesDir) {
  for (const file of readdirSync(samplesDir).sort()) {
    if (!file.endsWith(".tsx")) continue;
    const output = compile(resolve(samplesDir, file), file);
    writeFileSync(resolve(samplesDir, file.replace(/\.tsx$/, ".js")), output);
  }
}
