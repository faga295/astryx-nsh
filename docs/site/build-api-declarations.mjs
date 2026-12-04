// Emit public Package Surface declarations (api.d.ts) by combining native Rust declarations
// with TypeScript compiler .d.ts output for every nsh.json export entry.
import { execFileSync } from "node:child_process";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const outputPath = process.argv[2];
if (!outputPath) throw new Error("Expected output path for api.d.ts");

const siteDir = dirname(fileURLToPath(import.meta.url));
const root = resolve(siteDir, "../..");
const manifest = JSON.parse(readFileSync(resolve(root, "nsh.json"), "utf8"));
const packageExports = manifest.exports ?? {};

const nativeDts = execFileSync(
  "cargo",
  ["run", "--quiet", "--locked", "--example", "declarations"],
  { cwd: root, encoding: "utf8", maxBuffer: 16 * 1024 * 1024 },
);

const virtualNshDts = `
export namespace JSX {
  export type Element = unknown;
}
export interface ViewRef {
  measure(): Promise<{ bounds: { size: { width: number; height: number } } } | null>;
}
export type StyleProp = unknown;
export type ViewStyle = Record<string, unknown>;
export type ImageAsset = unknown;
export interface ComponentHostProps {
  key?: string | number;
  class?: string;
  style?: StyleProp;
  testId?: string;
  children?: unknown;
}
export interface Signal<T> {
  (): T;
  set(value: T): void;
  update(updater: (prev: T) => T): void;
}
export declare function signal<T>(initial: T): Signal<T>;
export declare function computed<T>(read: () => T): () => T;
export declare function effect(run: () => void | (() => void)): void;
export declare function cleanup(fn: () => void): void;
export declare function untracked<T>(read: () => T): T;
export declare function locale(): string;
export declare function platform(): string;
export declare function context<T>(initial: T): {
  (): T;
  Provider: (props: { value: T; children?: JSX.Element }) => JSX.Element;
};
export declare const View: (props: Record<string, unknown>) => JSX.Element;
export declare const Text: (props: Record<string, unknown>) => JSX.Element;
export declare const List: (props: Record<string, unknown>) => JSX.Element;
`;

const virtualNshBaseDts = `
export namespace markdown {
  export type Document = unknown;
}
export declare const DatePicker: (props: Record<string, unknown>) => unknown;
export declare const TimeField: (props: Record<string, unknown>) => unknown;
`;

// Parse src/index.ts to determine which symbols come directly from astryx-nsh/native.
const indexPath = resolve(root, packageExports["astryx-nsh"]);
const indexSource = ts.createSourceFile(
  indexPath,
  readFileSync(indexPath, "utf8"),
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TS,
);

const nativeValueExports = new Set();
const nativeTypeExports = new Set();
for (const stmt of indexSource.statements) {
  if (
    ts.isExportDeclaration(stmt) &&
    stmt.moduleSpecifier &&
    ts.isStringLiteral(stmt.moduleSpecifier) &&
    stmt.moduleSpecifier.text === "astryx-nsh/native" &&
    stmt.exportClause &&
    ts.isNamedExports(stmt.exportClause)
  ) {
    for (const el of stmt.exportClause.elements) {
      const exported = (el.propertyName ?? el.name).text;
      if (stmt.isTypeOnly || el.isTypeOnly) nativeTypeExports.add(exported);
      else nativeValueExports.add(exported);
    }
  }
}

// Compile TSX/TS package entries with TypeScript to emit exact .d.ts declarations.
const virtualFiles = new Map([
  [resolve(root, ".virtual/nsh.d.ts"), virtualNshDts],
  [resolve(root, ".virtual/nsh-base.d.ts"), virtualNshBaseDts],
  [resolve(root, ".virtual/astryx-native.d.ts"), nativeDts
    .replace('from "./nsh/base"', 'from "./nsh-base"')
    .replace('from "./nsh/types"', 'from "./nsh"')],
]);

const compilerOptions = {
  target: ts.ScriptTarget.ES2023,
  module: ts.ModuleKind.ESNext,
  moduleResolution: ts.ModuleResolutionKind.Bundler,
  jsx: ts.JsxEmit.Preserve,
  jsxImportSource: "nsh",
  declaration: true,
  emitDeclarationOnly: true,
  strict: false,
  skipLibCheck: true,
  baseUrl: root,
  paths: {
    "nsh": [".virtual/nsh.d.ts"],
    "nsh/base": [".virtual/nsh-base.d.ts"],
    "nsh/jsx-runtime": [".virtual/nsh.d.ts"],
    "astryx-nsh/native": [".virtual/astryx-native.d.ts"],
    ...Object.fromEntries(
      Object.entries(packageExports).map(([spec, rel]) => [spec, [rel]]),
    ),
  },
};

const baseHost = ts.createCompilerHost(compilerOptions, true);
const emittedDts = new Map();
const host = {
  ...baseHost,
  fileExists(fileName) {
    const resolved = resolve(fileName);
    return virtualFiles.has(resolved) || baseHost.fileExists(fileName);
  },
  readFile(fileName) {
    const resolved = resolve(fileName);
    if (virtualFiles.has(resolved)) return virtualFiles.get(resolved);
    return baseHost.readFile(fileName);
  },
  getSourceFile(fileName, languageVersion, onError, shouldCreateNewSourceFile) {
    const resolved = resolve(fileName);
    if (virtualFiles.has(resolved)) {
      return ts.createSourceFile(fileName, virtualFiles.get(resolved), languageVersion, true);
    }
    return baseHost.getSourceFile(fileName, languageVersion, onError, shouldCreateNewSourceFile);
  },
  writeFile(fileName, text) {
    if (fileName.endsWith(".d.ts")) {
      emittedDts.set(resolve(fileName), text);
    }
  },
};

const entryFiles = [...new Set(Object.values(packageExports).map((rel) => resolve(root, rel)))];
const program = ts.createProgram(entryFiles, compilerOptions, host);
program.emit();

function statementName(stmt) {
  if (
    ts.isInterfaceDeclaration(stmt) ||
    ts.isTypeAliasDeclaration(stmt) ||
    ts.isFunctionDeclaration(stmt) ||
    ts.isClassDeclaration(stmt) ||
    ts.isEnumDeclaration(stmt)
  ) {
    return stmt.name?.text ?? null;
  }
  if (ts.isVariableStatement(stmt)) {
    const first = stmt.declarationList.declarations[0];
    if (first && ts.isIdentifier(first.name)) return first.name.text;
  }
  return null;
}

function isExported(stmt) {
  return Boolean(
    ts.canHaveModifiers(stmt) &&
      ts.getModifiers(stmt)?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword),
  );
}

function sliceWithLeadingComments(sourceText, stmt) {
  const ranges = ts.getLeadingCommentRanges(sourceText, stmt.pos) ?? [];
  const jsdoc = ranges.filter((r) => sourceText.slice(r.pos, r.pos + 3) === "/**");
  const start = jsdoc.length ? jsdoc[0].pos : stmt.getStart();
  return sourceText.slice(start, stmt.end).trim();
}

function classToInterfaceText(sourceText, stmt) {
  const comments = (ts.getLeadingCommentRanges(sourceText, stmt.pos) ?? [])
    .filter((r) => sourceText.slice(r.pos, r.pos + 3) === "/**")
    .map((r) => sourceText.slice(r.pos, r.end))
    .join("\n");
  const members = [];
  for (const member of stmt.members) {
    if (ts.isConstructorDeclaration(member)) continue;
    if (
      ts.canHaveModifiers(member) &&
      ts.getModifiers(member)?.some((m) => m.kind === ts.SyntaxKind.StaticKeyword)
    ) {
      continue;
    }
    const memberComments = (ts.getLeadingCommentRanges(sourceText, member.pos) ?? [])
      .filter((r) => sourceText.slice(r.pos, r.pos + 3) === "/**")
      .map((r) => "  " + sourceText.slice(r.pos, r.end).trim())
      .join("\n");
    if (ts.isGetAccessorDeclaration(member) && member.name) {
      const hasSetter = stmt.members.some(
        (m) => ts.isSetAccessorDeclaration(m) && m.name.getText() === member.name.getText(),
      );
      const typeText = member.type ? member.type.getText() : "unknown";
      const line = `  ${hasSetter ? "" : "readonly "}${member.name.getText()}: ${typeText};`;
      members.push(memberComments ? `${memberComments}\n${line}` : line);
    } else if (ts.isMethodDeclaration(member) && member.name) {
      const sig = sourceText.slice(member.name.getStart(), member.end).trim();
      const line = `  ${sig.endsWith(";") ? sig : sig + ";"}`;
      members.push(memberComments ? `${memberComments}\n${line}` : line);
    } else if (ts.isPropertyDeclaration(member) && member.name) {
      const line = "  " + sourceText.slice(member.getStart(), member.end).trim();
      members.push(memberComments ? `${memberComments}\n${line}` : line);
    }
  }
  const body = `export interface ${stmt.name.text} {\n${members.join("\n")}\n}`;
  return comments ? `${comments}\n${body}` : body;
}

// 1. Collect TSX-authored declarations from emitted .d.ts files (excluding src/index.d.ts re-exports,
//    except root's own BaseTypeahead / BaseTypeaheadProps).
const tsxDeclarations = new Map();
for (const [dtsPath, text] of emittedDts) {
  const isRootIndex = dtsPath === resolve(root, "src/index.d.ts");
  const sf = ts.createSourceFile(dtsPath, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  for (const stmt of sf.statements) {
    if (!isExported(stmt)) continue;
    const name = statementName(stmt);
    if (!name) continue;
    if (isRootIndex && name !== "BaseTypeaheadProps" && name !== "BaseTypeahead") continue;
    if (name === "BaseTypeaheadProps" && !isRootIndex) continue;
    if (name === "BaseTypeahead" && !isRootIndex) continue;
    // Strip `import("...").` qualifiers produced by isolated file emission.
    const cleaned = sliceWithLeadingComments(text, stmt).replace(
      /import\("[^"]+"\)\./g,
      "",
    );
    if (!tsxDeclarations.has(name)) {
      tsxDeclarations.set(name, cleaned);
    }
  }
}

// 2. Filter native declarations to strictly those on the public Package Surface (plus any shared
//    value-object helper interfaces referenced by public declarations, never *Bridge or internal bindings).
const forbiddenInternal = new Set([
  "AbortProbeBridge",
  "LanguageBridge",
  "NativeContentBridge",
  "NativeRendererBridge",
  "MarkdownDiagnostics",
  "NativeMenuTriggerBridge",
  "NativeMenuTriggerRefBridge",
  "MultiSelectorKeyHandler",
  "PowerSearchSaveBridge",
  "NativeLinkClick",
  "NativeRouterLink",
  "NativeRouterLinkProps",
  "ComponentIconProvider",
  "ComponentIconProviderProps",
  "TableRowStatusMarker",
  "TableRowStatusMarkerProps",
  "ColumnSettingsTransform",
  "ColumnSettingsTarget",
  "ColumnSettingsActions",
  "RowIndexTarget",
  "TableRowSelectionBinding",
  "TableDetailBinding",
  "TableTreeBinding",
  "TableGeometry",
  "TableColumnGeometry",
  "CommandPaletteActions",
  "tablePluginSlots",
  "tableCollationRanks",
]);

// Also include native types re-exported by subpaths (e.g. TableBodyProps, SearchSource, etc.).
const allowedNativeNames = new Set([...nativeValueExports, ...nativeTypeExports]);
for (const rel of Object.values(packageExports)) {
  const entryFile = resolve(root, rel);
  const sf = ts.createSourceFile(entryFile, readFileSync(entryFile, "utf8"), ts.ScriptTarget.Latest, true);
  for (const stmt of sf.statements) {
    if (
      ts.isExportDeclaration(stmt) &&
      stmt.moduleSpecifier &&
      ts.isStringLiteral(stmt.moduleSpecifier) &&
      stmt.moduleSpecifier.text === "astryx-nsh/native" &&
      stmt.exportClause &&
      ts.isNamedExports(stmt.exportClause)
    ) {
      for (const el of stmt.exportClause.elements) {
        allowedNativeNames.add(el.name.text);
      }
    }
  }
}

const nativeSf = ts.createSourceFile("native.d.ts", nativeDts, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
const headerImports = [];
const outputBlocks = [];
const emittedNames = new Set();

for (const stmt of nativeSf.statements) {
  if (ts.isImportDeclaration(stmt)) {
    headerImports.push(nativeDts.slice(stmt.getStart(), stmt.end).trim());
    continue;
  }
  const name = statementName(stmt);
  if (!name || forbiddenInternal.has(name)) continue;
  // If TSX overrides this declaration (e.g. generic TableProps<T>, TypeaheadProps<T>), prefer TSX's version.
  if (tsxDeclarations.has(name)) continue;
  if (!allowedNativeNames.has(name)) continue;

  if (ts.isClassDeclaration(stmt) && nativeTypeExports.has(name) && !nativeValueExports.has(name)) {
    outputBlocks.push(classToInterfaceText(nativeDts, stmt));
  } else {
    outputBlocks.push(sliceWithLeadingComments(nativeDts, stmt));
  }
  emittedNames.add(name);
}

for (const [name, block] of tsxDeclarations) {
  if (forbiddenInternal.has(name) || emittedNames.has(name)) continue;
  outputBlocks.push(block);
  emittedNames.add(name);
}

const finalDts = [
  "// Generated public Package Surface declarations for astryx-nsh.",
  ...headerImports,
  "",
  outputBlocks.join("\n\n"),
  "",
].join("\n");

writeFileSync(resolve(outputPath), finalDts);
