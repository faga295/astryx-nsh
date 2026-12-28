// Build a single page-embedded NSH web player with per-component side WASM splitting.
import { execFileSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readdirSync,
  readFileSync,
  rmSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { basename, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const args = process.argv.slice(2);
const prepareOnly = args.includes("--prepare-only");
const outArg = args.find((arg) => arg !== "--prepare-only");
if (!prepareOnly && !outArg) {
  throw new Error("Expected an output directory (or --prepare-only)");
}

const root = fileURLToPath(new URL("../../", import.meta.url));
const siteRoot = resolve(root, "docs/site");
const docsRoot = resolve(root, "docs");
const localDir = resolve(root, ".local");
const playerAppDir = resolve(localDir, "player-app");
const demosDir = resolve(playerAppDir, "demos");

function stripLineComments(text) {
  return text
    .split("\n")
    .map((line) => line.replace(/\/\/.*$/, ""))
    .join("\n");
}

function normalizeTargetSpecifier(rawSpecifier) {
  if (rawSpecifier.startsWith("./components/")) {
    return `../../../src/components/${rawSpecifier.slice("./components/".length)}`;
  }
  return rawSpecifier;
}

function parseRootExports(indexSource) {
  const valueExports = new Map();
  const typeExports = new Map();

  const blockRegex = /export\s+(type\s+)?\{([^}]*)\}\s*from\s*["']([^"']+)["']\s*;/g;
  for (const match of indexSource.matchAll(blockRegex)) {
    const isBlockType = Boolean(match[1]);
    const body = stripLineComments(match[2]);
    const specifier = normalizeTargetSpecifier(match[3]);
    for (const rawItem of body.split(",")) {
      const item = rawItem.trim();
      if (!item) continue;
      let isType = isBlockType;
      let spec = item;
      if (spec.startsWith("type ")) {
        isType = true;
        spec = spec.slice("type ".length).trim();
      }
      const asParts = spec.split(/\s+as\s+/);
      const importedName = asParts[0].trim();
      const exportedName = (asParts[1] ?? asParts[0]).trim();
      const target = { specifier, importedName };
      if (isType) {
        typeExports.set(exportedName, target);
      } else {
        valueExports.set(exportedName, target);
      }
    }
  }

  if (indexSource.includes("export const BaseTypeahead")) {
    valueExports.set("BaseTypeahead", {
      specifier: "astryx-nsh/Typeahead",
      importedName: "BaseTypeahead",
    });
  }
  if (indexSource.includes("export type BaseTypeaheadProps")) {
    typeExports.set("BaseTypeaheadProps", {
      specifier: "astryx-nsh/Typeahead",
      importedName: "BaseTypeaheadProps",
    });
  }

  return { valueExports, typeExports };
}

function rewriteAstryxImports(source, demoId, { valueExports, typeExports }) {
  const importRegex = /import\s+(type\s+)?\{([^}]*)\}\s*from\s*["']astryx-nsh["']\s*;?/g;

  const rewritten = source.replace(importRegex, (_full, typePrefix, rawBody) => {
    const isStmtType = Boolean(typePrefix);
    const body = stripLineComments(rawBody);
    const grouped = new Map();

    const addBinding = (specifier, entry) => {
      let list = grouped.get(specifier);
      if (!list) {
        list = [];
        grouped.set(specifier, list);
      }
      list.push(entry);
    };

    for (const rawItem of body.split(",")) {
      const item = rawItem.trim();
      if (!item) continue;
      let isType = isStmtType;
      let spec = item;
      if (spec.startsWith("type ")) {
        isType = true;
        spec = spec.slice("type ".length).trim();
      }
      const asParts = spec.split(/\s+as\s+/);
      const importedFromRoot = asParts[0].trim();
      const localName = (asParts[1] ?? asParts[0]).trim();

      if (isType) {
        const target = typeExports.get(importedFromRoot) ?? valueExports.get(importedFromRoot);
        if (!target) {
          continue;
        }
        const clause =
          target.importedName === localName
            ? `type ${target.importedName}`
            : `type ${target.importedName} as ${localName}`;
        addBinding(target.specifier, { isType: true, clause });
      } else {
        const target = valueExports.get(importedFromRoot);
        if (!target) {
          throw new Error(
            `[${demoId}] Unmapped value import "${importedFromRoot}" from "astryx-nsh" (check src/index.ts)`,
          );
        }
        const clause =
          target.importedName === localName
            ? target.importedName
            : `${target.importedName} as ${localName}`;
        addBinding(target.specifier, { isType: false, clause });
      }
    }

    const lines = [];
    for (const [specifier, bindings] of grouped) {
      const allType = bindings.every((entry) => entry.isType);
      if (allType) {
        const stripped = bindings.map((entry) => entry.clause.replace(/^type\s+/, ""));
        lines.push(`import type { ${stripped.join(", ")} } from ${JSON.stringify(specifier)};`);
      } else {
        lines.push(`import { ${bindings.map((entry) => entry.clause).join(", ")} } from ${JSON.stringify(specifier)};`);
      }
    }
    return lines.join("\n");
  });

  if (/from\s+["']astryx-nsh["']/.test(rewritten)) {
    throw new Error(`[${demoId}] Residual barrel import from "astryx-nsh" after rewrite`);
  }
  return rewritten;
}

function removeMountFromNshImport(source) {
  const nshImportRegex = /import\s+\{([^}]*)\}\s*from\s*["']nsh["']\s*;?/g;
  return source.replace(nshImportRegex, (full, rawBody) => {
    const items = rawBody
      .split(",")
      .map((item) => item.trim())
      .filter(Boolean);
    const filtered = items.filter((item) => {
      const bare = item.replace(/^type\s+/, "").trim();
      const first = bare.split(/\s+as\s+/)[0].trim();
      return first !== "mount";
    });
    if (filtered.length === items.length) return full;
    if (filtered.length === 0) return "";
    return `import { ${filtered.join(", ")} } from "nsh";`;
  });
}

function isIdentChar(ch) {
  return /[A-Za-z0-9_$]/.test(ch);
}

function rewriteTopLevelMount(source, demoId) {
  const len = source.length;
  let index = 0;
  let braceDepth = 0;
  let parenDepth = 0;
  const matches = [];

  const skipString = (quote) => {
    index += 1;
    while (index < len) {
      const ch = source[index];
      if (ch === "\\") {
        index += 2;
        continue;
      }
      if (ch === quote) {
        index += 1;
        return;
      }
      index += 1;
    }
  };

  const skipTemplate = () => {
    index += 1;
    while (index < len) {
      const ch = source[index];
      if (ch === "\\") {
        index += 2;
        continue;
      }
      if (ch === "`") {
        index += 1;
        return;
      }
      if (ch === "$" && source[index + 1] === "{") {
        index += 2;
        let exprDepth = 1;
        while (index < len && exprDepth > 0) {
          const inner = source[index];
          if (inner === "'" || inner === '"') {
            skipString(inner);
          } else if (inner === "`") {
            skipTemplate();
          } else if (inner === "/" && source[index + 1] === "/") {
            index += 2;
            while (index < len && source[index] !== "\n") index += 1;
          } else if (inner === "/" && source[index + 1] === "*") {
            index += 2;
            while (index < len && !(source[index] === "*" && source[index + 1] === "/")) index += 1;
            index += 2;
          } else if (inner === "{") {
            exprDepth += 1;
            index += 1;
          } else if (inner === "}") {
            exprDepth -= 1;
            index += 1;
          } else {
            index += 1;
          }
        }
        continue;
      }
      index += 1;
    }
  };

  while (index < len) {
    const ch = source[index];
    if (ch === "'" || ch === '"') {
      skipString(ch);
      continue;
    }
    if (ch === "`") {
      skipTemplate();
      continue;
    }
    if (ch === "/" && source[index + 1] === "/") {
      index += 2;
      while (index < len && source[index] !== "\n") index += 1;
      continue;
    }
    if (ch === "/" && source[index + 1] === "*") {
      index += 2;
      while (index < len && !(source[index] === "*" && source[index + 1] === "/")) index += 1;
      index += 2;
      continue;
    }
    if (ch === "{") {
      braceDepth += 1;
      index += 1;
      continue;
    }
    if (ch === "}") {
      braceDepth = Math.max(0, braceDepth - 1);
      index += 1;
      continue;
    }
    if (ch === "(") {
      parenDepth += 1;
      index += 1;
      continue;
    }
    if (ch === ")") {
      parenDepth = Math.max(0, parenDepth - 1);
      index += 1;
      continue;
    }

    if (
      braceDepth === 0 &&
      parenDepth === 0 &&
      source.startsWith("mount", index) &&
      (index === 0 || !isIdentChar(source[index - 1])) &&
      !isIdentChar(source[index + 5] ?? "")
    ) {
      const start = index;
      let cursor = index + 5;
      while (cursor < len && /\s/.test(source[cursor])) cursor += 1;
      if (source[cursor] === "(") {
        const argStart = cursor + 1;
        index = argStart;
        let callDepth = 1;
        while (index < len && callDepth > 0) {
          const inner = source[index];
          if (inner === "'" || inner === '"') {
            skipString(inner);
          } else if (inner === "`") {
            skipTemplate();
          } else if (inner === "/" && source[index + 1] === "/") {
            index += 2;
            while (index < len && source[index] !== "\n") index += 1;
          } else if (inner === "/" && source[index + 1] === "*") {
            index += 2;
            while (index < len && !(source[index] === "*" && source[index + 1] === "/")) index += 1;
            index += 2;
          } else if (inner === "(") {
            callDepth += 1;
            index += 1;
          } else if (inner === ")") {
            callDepth -= 1;
            index += 1;
          } else {
            index += 1;
          }
        }
        if (callDepth !== 0) {
          throw new Error(`[${demoId}] Unterminated top-level mount(...) call`);
        }
        const argEnd = index - 1;
        let end = index;
        while (end < len && /[ \t]/.test(source[end])) end += 1;
        if (source[end] === ";") end += 1;
        matches.push({ start, end, expr: source.slice(argStart, argEnd).trim() });
        index = end;
        continue;
      }
    }
    index += 1;
  }

  if (matches.length !== 1) {
    throw new Error(`[${demoId}] Expected exactly 1 top-level mount(...) call, found ${matches.length}`);
  }
  const [{ start, end, expr }] = matches;
  return `${source.slice(0, start)}export default (${expr});${source.slice(end)}`;
}

function loadCatalogEntries() {
  const catalogDir = resolve(siteRoot, "src/catalog");
  const files = readdirSync(catalogDir)
    .filter((file) => file.endsWith(".json"))
    .sort();
  return files.map((file) => {
    const parsed = JSON.parse(readFileSync(join(catalogDir, file), "utf8"));
    if (!parsed.id || !parsed.tsxExample) {
      throw new Error(`Invalid catalog entry ${file}`);
    }
    return { id: parsed.id, tsxExample: parsed.tsxExample };
  });
}

function preparePlayerApp() {
  const exportMaps = parseRootExports(readFileSync(resolve(root, "src/index.ts"), "utf8"));
  const catalogEntries = loadCatalogEntries();

  mkdirSync(playerAppDir, { recursive: true });
  rmSync(demosDir, { recursive: true, force: true });
  mkdirSync(demosDir, { recursive: true });

  writeFileSync(
    resolve(playerAppDir, "nsh.json"),
    JSON.stringify(
      {
        name: "AstryxPlayer",
        id: "dev.astryx.nsh.docs.player",
        entry: "App.tsx",
        dependencies: {
          "astryx-nsh": {
            path: "../..",
          },
        },
      },
      null,
      2,
    ) + "\n",
  );

  for (const { id, tsxExample } of catalogEntries) {
    const raw = readFileSync(resolve(docsRoot, tsxExample), "utf8");
    const deBarreled = rewriteAstryxImports(raw, id, exportMaps);
    const withoutMountImport = removeMountFromNshImport(deBarreled);
    const exportedDemo = rewriteTopLevelMount(withoutMountImport, id);
    writeFileSync(resolve(demosDir, `${id}.tsx`), exportedDemo);
  }

  const registryEntries = catalogEntries
    .map(({ id }) => `  ${JSON.stringify(id)}: () => import("./demos/${id}"),`)
    .join("\n");

  const appSource = `import "../../src/components/web-attributes";
import { host, mount, Text, View } from "nsh";

const demos: Record<string, () => Promise<{ default: () => unknown }>> = {
${registryEntries}
};

const name = (host.params as { demo?: string } | null)?.demo ?? "";
const loader = demos[name];
if (!loader) {
  mount(() => (
    <View class="p-6">
      <Text>{\`Unknown demo: \${name || "(missing)"}\`}</Text>
    </View>
  ));
} else {
  const mod = await loader();
  mount(mod.default as () => never);
}
`;

  writeFileSync(resolve(playerAppDir, "App.tsx"), appSource);
  return catalogEntries;
}

const SKIP_TOP_LEVEL_PATTERNS = [
  /^index\.html$/,
  /^manifest\.webmanifest$/,
  /^nsh-page\.[^.]+\.css$/,
  /^nsh-prefetch\.[^.]+\.js$/,
  /^nsh-start\.[^.]+\.js$/,
];

function copyPackagedAssets(srcDir, dstDir) {
  rmSync(dstDir, { recursive: true, force: true });
  mkdirSync(dstDir, { recursive: true });

  for (const entry of readdirSync(srcDir, { withFileTypes: true })) {
    const name = entry.name;
    if (name.endsWith(".gz") || name.endsWith(".br")) continue;
    if (SKIP_TOP_LEVEL_PATTERNS.some((pattern) => pattern.test(name))) continue;

    const srcPath = join(srcDir, name);
    const dstPath = join(dstDir, name);
    if (entry.isDirectory()) {
      cpSync(srcPath, dstPath, {
        recursive: true,
        filter: (filePath) => !filePath.endsWith(".gz") && !filePath.endsWith(".br"),
      });
    } else {
      cpSync(srcPath, dstPath);
    }
  }
}

function extractManifestFromIndexHtml(indexHtmlPath) {
  const html = readFileSync(indexHtmlPath, "utf8");
  const match = html.match(
    /<script\s+type="application\/json"\s+id="nsh-app">([\s\S]*?)<\/script>/,
  );
  if (!match) {
    throw new Error(`Could not find <script id="nsh-app"> in ${indexHtmlPath}`);
  }
  return JSON.parse(match[1]);
}

function formatMiB(bytes) {
  return `${(bytes / (1024 * 1024)).toFixed(2)} MiB`;
}

function verifyPlayerOutput(outDir, manifest, expectedDemoCount) {
  for (const key of ["wasm", "runtime", "code"]) {
    const rel = manifest[key];
    if (!rel) throw new Error(`manifest.json is missing required field "${key}"`);
    const filePath = resolve(outDir, rel);
    if (!existsSync(filePath)) {
      throw new Error(`manifest.${key} points to missing file: ${rel}`);
    }
  }

  const mainWasmBytes = statSync(resolve(outDir, manifest.wasm)).size;
  const maxMainWasmBytes = 9 * 1024 * 1024;
  if (mainWasmBytes >= maxMainWasmBytes) {
    throw new Error(
      `Main player WASM ${manifest.wasm} is ${formatMiB(mainWasmBytes)} (budget < ${formatMiB(maxMainWasmBytes)}); check for barrel import regression.`,
    );
  }

  const sides = manifest.sides ?? {};
  const sideCount = Object.keys(sides).length;
  if (sideCount <= 20) {
    throw new Error(
      `Expected > 20 WASM side modules, found ${sideCount}; check for barrel import regression.`,
    );
  }

  const chunks = manifest.chunks ?? {};
  const chunkCount = Object.keys(chunks).length;
  if (chunkCount < expectedDemoCount) {
    throw new Error(
      `Expected at least ${expectedDemoCount} demo chunks, found ${chunkCount}.`,
    );
  }

  const chunkSides = manifest.chunkSides ?? {};
  const chunkSideCount = Object.keys(chunkSides).length;
  if (chunkSideCount <= 20) {
    throw new Error(
      `Expected > 20 chunkSides entries, found ${chunkSideCount}.`,
    );
  }

  const setSide = Object.entries(sides).find(([name]) => name.endsWith("____set"));
  const setSizeLabel = setSide
    ? `, set side ${formatMiB(statSync(resolve(outDir, setSide[1].url)).size)}`
    : "";

  console.log(
    `[build-player] OK: main ${basename(manifest.wasm)} ${formatMiB(mainWasmBytes)}${setSizeLabel}, ${sideCount} side modules, ${chunkCount} chunks (${chunkSideCount} with side mappings).`,
  );
}

const catalogEntries = preparePlayerApp();
if (prepareOnly) {
  console.log(`[build-player] Prepared ${catalogEntries.length} demos in ${playerAppDir}`);
  process.exit(0);
}

const outDir = resolve(outArg);
mkdirSync(localDir, { recursive: true });
const tmpOutDir = mkdtempSync(join(localDir, "player-out."));
try {
  execFileSync("nsh", ["package", "--target", "web", "-o", tmpOutDir, playerAppDir], {
    cwd: root,
    stdio: "inherit",
  });
  const packagedDir = join(tmpOutDir, "AstryxPlayer");
  const indexHtmlPath = join(packagedDir, "index.html");
  if (!existsSync(indexHtmlPath)) {
    throw new Error(`Expected packaged web output at ${indexHtmlPath}`);
  }
  const manifest = extractManifestFromIndexHtml(indexHtmlPath);
  copyPackagedAssets(packagedDir, outDir);
  writeFileSync(join(outDir, "manifest.json"), JSON.stringify(manifest, null, 2) + "\n");
  verifyPlayerOutput(outDir, manifest, catalogEntries.length);
} finally {
  rmSync(tmpOutDir, { recursive: true, force: true });
}
