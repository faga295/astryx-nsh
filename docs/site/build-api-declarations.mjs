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
export declare function windowSize(): { width: number; height: number };
export declare function colorScheme(): "light" | "dark";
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
const nativeValueAliases = [];
const nativeTypeAliases = [];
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
      const alias = el.propertyName ? el.name.text : null;
      if (stmt.isTypeOnly || el.isTypeOnly) {
        nativeTypeExports.add(exported);
        if (alias && alias !== exported) nativeTypeAliases.push({ alias, orig: exported });
      } else {
        nativeValueExports.add(exported);
        if (alias && alias !== exported) nativeValueAliases.push({ alias, orig: exported });
      }
    }
  }
}

// Compile TSX/TS package entries with TypeScript to emit exact .d.ts declarations.
const virtualFiles = new Map([
  [resolve(root, ".virtual/nsh.d.ts"), virtualNshDts],
  [resolve(root, ".virtual/nsh-base.d.ts"), virtualNshBaseDts],
  [
    resolve(root, ".virtual/astryx-native.d.ts"),
    nativeDts
      .replace('from "./nsh/base"', 'from "./nsh-base"')
      .replace('from "./nsh/types"', 'from "./nsh"'),
  ],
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
    nsh: [".virtual/nsh.d.ts"],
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

function sliceJsDocOnly(sourceText, node) {
  const ranges = ts.getLeadingCommentRanges(sourceText, node.pos) ?? [];
  const jsdocs = ranges.filter((r) => sourceText.slice(r.pos, r.pos + 3) === "/**");
  if (!jsdocs.length) return "";
  return jsdocs.map((r) => sourceText.slice(r.pos, r.end).trim()).join("\n");
}

function sliceWithLeadingComments(sourceText, stmt) {
  const ranges = ts.getLeadingCommentRanges(sourceText, stmt.pos) ?? [];
  const jsdoc = ranges.filter((r) => sourceText.slice(r.pos, r.pos + 3) === "/**");
  const start = jsdoc.length ? jsdoc[0].pos : stmt.getStart();
  return sourceText.slice(start, stmt.end).trim();
}

function classToInterfaceText(sourceText, stmt) {
  const comments = sliceJsDocOnly(sourceText, stmt);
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

// Parse native declarations upfront so TSX wrapper interfaces can resolve native bases & members.
const nativeSf = ts.createSourceFile(
  "native.d.ts",
  nativeDts,
  ts.ScriptTarget.Latest,
  true,
  ts.ScriptKind.TS,
);
const nativeInterfacesByName = new Map();
const nativeTypeAliasesByName = new Map();
const nativeStmtsByName = new Map();
for (const stmt of nativeSf.statements) {
  const name = statementName(stmt);
  if (!name) continue;
  const list = nativeStmtsByName.get(name) ?? [];
  list.push(stmt);
  nativeStmtsByName.set(name, list);
  if (ts.isInterfaceDeclaration(stmt) && !nativeInterfacesByName.has(name)) {
    nativeInterfacesByName.set(name, stmt);
  } else if (ts.isTypeAliasDeclaration(stmt) && !nativeTypeAliasesByName.has(name)) {
    nativeTypeAliasesByName.set(name, stmt);
  }
}

// Compute the exact set of publicly exported symbols from all nsh.json entry points.
const checker = program.getTypeChecker();
const publicExportedNames = new Set();
for (const entryFile of entryFiles) {
  const sf = program.getSourceFile(entryFile);
  if (!sf) continue;
  const modSym = checker.getSymbolAtLocation(sf);
  if (!modSym) continue;
  for (const exp of checker.getExportsOfModule(modSym)) {
    publicExportedNames.add(exp.getName());
  }
}

// Collect all native symbols re-exported directly OR via import + local export across src/.
const srcRoot = resolve(root, "src");
const allowedNativeNames = new Set([...nativeValueExports, ...nativeTypeExports]);
for (const sf of program.getSourceFiles()) {
  if (sf.isDeclarationFile) continue;
  const resolved = resolve(sf.fileName);
  if (!resolved.startsWith(srcRoot)) continue;

  const localToNative = new Map();
  for (const stmt of sf.statements) {
    if (
      ts.isImportDeclaration(stmt) &&
      ts.isStringLiteral(stmt.moduleSpecifier) &&
      stmt.moduleSpecifier.text === "astryx-nsh/native" &&
      stmt.importClause?.namedBindings &&
      ts.isNamedImports(stmt.importClause.namedBindings)
    ) {
      for (const el of stmt.importClause.namedBindings.elements) {
        const orig = (el.propertyName ?? el.name).text;
        localToNative.set(el.name.text, orig);
      }
    }
  }

  for (const stmt of sf.statements) {
    if (!ts.isExportDeclaration(stmt) || !stmt.exportClause || !ts.isNamedExports(stmt.exportClause)) {
      continue;
    }
    if (
      stmt.moduleSpecifier &&
      ts.isStringLiteral(stmt.moduleSpecifier) &&
      stmt.moduleSpecifier.text === "astryx-nsh/native"
    ) {
      for (const el of stmt.exportClause.elements) {
        allowedNativeNames.add((el.propertyName ?? el.name).text);
      }
    } else if (!stmt.moduleSpecifier) {
      for (const el of stmt.exportClause.elements) {
        const local = (el.propertyName ?? el.name).text;
        const orig = localToNative.get(local);
        if (orig) allowedNativeNames.add(orig);
      }
    }
  }
}

// Map module specifier -> emitted .d.ts path so cross-file wrapper aliases resolve cleanly.
const exportSpecToDtsPath = new Map();
for (const [spec, rel] of Object.entries(packageExports)) {
  const abs = resolve(root, rel).replace(/\.(tsx?|mts|cts)$/, ".d.ts");
  if (emittedDts.has(abs)) exportSpecToDtsPath.set(spec, abs);
}

function resolveModuleToDtsPath(spec, fromDtsPath) {
  if (exportSpecToDtsPath.has(spec)) return exportSpecToDtsPath.get(spec);
  if (spec.startsWith(".")) {
    const base = resolve(dirname(fromDtsPath), spec);
    for (const candidate of [base + ".d.ts", resolve(base, "index.d.ts")]) {
      if (emittedDts.has(candidate)) return candidate;
    }
  }
  return null;
}

function isNativeImportSpec(spec) {
  return spec === "astryx-nsh/native" || spec.includes("astryx-native");
}

function propertyKeyId(nameNode, sourceText) {
  if (ts.isIdentifier(nameNode) || ts.isStringLiteral(nameNode) || ts.isNumericLiteral(nameNode)) {
    return nameNode.text;
  }
  return sourceText.slice(nameNode.getStart(), nameNode.end).trim();
}

function getNativeMember(nativeIfaceName, memberName) {
  const iface = nativeInterfacesByName.get(nativeIfaceName);
  if (!iface) return null;
  for (const m of iface.members) {
    if ((ts.isPropertySignature(m) || ts.isMethodSignature(m)) && m.name) {
      if (propertyKeyId(m.name, nativeDts) === memberName) return m;
    }
  }
  return null;
}

function extractFunctionParamType(typeNode, paramIndex, sourceText) {
  let cur = typeNode;
  while (cur) {
    if (ts.isParenthesizedTypeNode(cur)) {
      cur = cur.type;
      continue;
    }
    if (ts.isUnionTypeNode(cur)) {
      const nonNull = cur.types.filter(
        (t) =>
          t.kind !== ts.SyntaxKind.NullKeyword &&
          t.kind !== ts.SyntaxKind.UndefinedKeyword &&
          !(ts.isLiteralTypeNode(t) && t.literal.kind === ts.SyntaxKind.NullKeyword),
      );
      if (nonNull.length === 1) {
        cur = nonNull[0];
        continue;
      }
    }
    break;
  }
  if (cur && ts.isFunctionTypeNode(cur)) {
    const param = cur.parameters[paramIndex];
    if (param?.type) {
      return sourceText.slice(param.type.getStart(), param.type.end).trim();
    }
  }
  return null;
}

function extractNativeExtractBranch(nativeAliasName, roleValue) {
  const alias = nativeTypeAliasesByName.get(nativeAliasName);
  if (!alias || !ts.isUnionTypeNode(alias.type)) return null;
  for (const branch of alias.type.types) {
    const txt = nativeDts.slice(branch.getStart(), branch.end).trim();
    if (txt.includes(`role: "${roleValue}"`) || txt.includes(`role: '${roleValue}'`)) {
      return txt;
    }
  }
  return null;
}

function cleanTypeExpressionText(rawText, fileCtx, options = {}) {
  let text = rawText.replace(/import\("[^"]+"\)\./g, "");

  // Resolve Parameters<NonNullable<NativeAlias["member"]>>[N]
  text = text.replace(
    /Parameters<NonNullable<([A-Za-z_$][\w$]*)\[["']([^"']+)["']\]>>\[(\d+)\]/g,
    (match, alias, memberName, indexStr) => {
      const nativeName = fileCtx.nativeAliases.get(alias);
      if (!nativeName) return match;
      const member = getNativeMember(nativeName, memberName);
      if (member && ts.isPropertySignature(member) && member.type) {
        const paramType = extractFunctionParamType(member.type, Number(indexStr), nativeDts);
        if (paramType) return paramType;
      }
      return match;
    },
  );

  // Resolve NativeAlias["member"]
  text = text.replace(
    /\b([A-Za-z_$][\w$]*)\[["']([^"']+)["']\]/g,
    (match, alias, memberName) => {
      const nativeName = fileCtx.nativeAliases.get(alias);
      if (!nativeName) return match;
      const member = getNativeMember(nativeName, memberName);
      if (member && ts.isPropertySignature(member) && member.type) {
        const memberType = nativeDts.slice(member.type.getStart(), member.type.end).trim();
        return memberType.includes("|") ? `(${memberType})` : memberType;
      }
      return match;
    },
  );

  // Resolve Extract<NativeMenu, { role: "dialog" }>
  text = text.replace(
    /Extract<([A-Za-z_$][\w$]*),\s*\{\s*role:\s*["']([^"']+)["'];?\s*\}>/g,
    (match, alias, roleVal) => {
      const nativeName = fileCtx.nativeAliases.get(alias);
      if (!nativeName) return match;
      return extractNativeExtractBranch(nativeName, roleVal) ?? match;
    },
  );

  // Rewrite remaining aliased native identifiers (e.g. NativeConfig -> UseTableRowIndexConfig)
  if (!options.keepNativeAliases) {
    for (const [alias, nativeName] of fileCtx.nativeAliases) {
      if (alias === nativeName) continue;
      if (alias === options.skipAlias) continue;
      text = text.replace(new RegExp(`\\b${alias}\\b`, "g"), nativeName);
    }
  }

  return text;
}

// Parse all emitted .d.ts files into rich file contexts.
const fileContexts = new Map();
for (const [dtsPath, text] of emittedDts) {
  const sf = ts.createSourceFile(dtsPath, text, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const nativeAliases = new Map();
  const crossFileAliases = new Map();
  const localTypeDecls = new Map();

  for (const stmt of sf.statements) {
    if (
      ts.isImportDeclaration(stmt) &&
      ts.isStringLiteral(stmt.moduleSpecifier) &&
      stmt.importClause?.namedBindings &&
      ts.isNamedImports(stmt.importClause.namedBindings)
    ) {
      const spec = stmt.moduleSpecifier.text;
      if (isNativeImportSpec(spec)) {
        for (const el of stmt.importClause.namedBindings.elements) {
          nativeAliases.set(el.name.text, (el.propertyName ?? el.name).text);
        }
      } else {
        const targetDtsPath = resolveModuleToDtsPath(spec, dtsPath);
        if (targetDtsPath) {
          for (const el of stmt.importClause.namedBindings.elements) {
            crossFileAliases.set(el.name.text, {
              targetDtsPath,
              importedName: (el.propertyName ?? el.name).text,
            });
          }
        }
      }
      continue;
    }

    const name = statementName(stmt);
    if (name && (ts.isInterfaceDeclaration(stmt) || ts.isTypeAliasDeclaration(stmt))) {
      localTypeDecls.set(name, stmt);
    }
  }

  fileContexts.set(dtsPath, { dtsPath, text, sf, nativeAliases, crossFileAliases, localTypeDecls });
}

function extractMembersFromList(memberNodes, sourceText, fileCtx) {
  const members = new Map();
  for (const m of memberNodes) {
    if (ts.isPropertySignature(m) && m.name) {
      const id = propertyKeyId(m.name, sourceText);
      if (id.startsWith("__")) continue;
      const keyText = sourceText.slice(m.name.getStart(), m.name.end).trim();
      const isReadonly = Boolean(
        ts.canHaveModifiers(m) &&
          ts.getModifiers(m)?.some((mod) => mod.kind === ts.SyntaxKind.ReadonlyKeyword),
      );
      const rawType = m.type ? sourceText.slice(m.type.getStart(), m.type.end).trim() : "unknown";
      const typeText = fileCtx ? cleanTypeExpressionText(rawType, fileCtx) : rawType;
      members.set(id, {
        kind: "prop",
        keyId: id,
        keyText,
        isReadonly,
        optional: Boolean(m.questionToken),
        typeText,
        jsdoc: sliceJsDocOnly(sourceText, m),
      });
    } else if (ts.isMethodSignature(m) && m.name) {
      const id = propertyKeyId(m.name, sourceText);
      if (id.startsWith("__")) continue;
      const keyText = sourceText.slice(m.name.getStart(), m.name.end).trim();
      const afterName = sourceText
        .slice(m.name.end, m.end)
        .trim()
        .replace(/^\?/, "")
        .replace(/;$/, "")
        .trim();
      const sigText = fileCtx ? cleanTypeExpressionText(afterName, fileCtx) : afterName;
      members.set(id, {
        kind: "method",
        keyId: id,
        keyText,
        optional: Boolean(m.questionToken),
        sigText,
        jsdoc: sliceJsDocOnly(sourceText, m),
      });
    } else {
      const raw = sourceText.slice(m.getStart(), m.end).trim();
      const cleaned = fileCtx ? cleanTypeExpressionText(raw, fileCtx) : raw;
      members.set(`__raw_${members.size}`, {
        kind: "raw",
        rawText: cleaned,
        jsdoc: sliceJsDocOnly(sourceText, m),
      });
    }
  }
  return members;
}

function extractNativeInterfaceShape(nativeName) {
  const iface = nativeInterfacesByName.get(nativeName);
  if (!iface) return null;
  const extendsList = [];
  if (iface.heritageClauses?.length) {
    const ext = iface.heritageClauses.find((c) => c.token === ts.SyntaxKind.ExtendsKeyword);
    if (ext) {
      for (const t of ext.types) {
        extendsList.push(nativeDts.slice(t.getStart(), t.end).trim());
      }
    }
  }
  const members = extractMembersFromList(iface.members, nativeDts, null);
  return { extendsList, members };
}

function cloneShape(shape) {
  const members = new Map();
  for (const [k, v] of shape.members) {
    members.set(k, { ...v });
  }
  return { extendsList: [...shape.extendsList], members };
}

function collectKeyNames(keyTypeNode, fileCtx, visiting) {
  const keys = new Set();
  function walk(node) {
    if (ts.isParenthesizedTypeNode(node)) {
      walk(node.type);
      return;
    }
    if (ts.isUnionTypeNode(node)) {
      for (const t of node.types) walk(t);
      return;
    }
    if (ts.isLiteralTypeNode(node) && (ts.isStringLiteral(node.literal) || ts.isNumericLiteral(node.literal))) {
      keys.add(node.literal.text);
      return;
    }
    if (ts.isTypeOperatorNode(node) && node.operator === ts.SyntaxKind.KeyOfKeyword) {
      const shape = resolveTypeNodeToShape(node.type, fileCtx, visiting);
      if (shape) {
        for (const k of shape.members.keys()) keys.add(k);
      }
    }
  }
  walk(keyTypeNode);
  return keys;
}

function mergeShapes(target, source) {
  for (const ext of source.extendsList) {
    if (!target.extendsList.includes(ext)) target.extendsList.push(ext);
  }
  for (const [k, v] of source.members) {
    const prev = target.members.get(k);
    if (prev && !v.jsdoc && prev.jsdoc) {
      target.members.set(k, { ...v, jsdoc: prev.jsdoc });
    } else {
      target.members.set(k, { ...v });
    }
  }
}

const resolvedShapesByFile = new Map();

function resolveTypeNodeToShape(node, fileCtx, visiting = new Set()) {
  if (ts.isParenthesizedTypeNode(node)) {
    return resolveTypeNodeToShape(node.type, fileCtx, visiting);
  }

  if (ts.isTypeLiteralNode(node)) {
    return {
      extendsList: [],
      members: extractMembersFromList(node.members, fileCtx.text, fileCtx),
    };
  }

  if (ts.isIntersectionTypeNode(node)) {
    const combined = { extendsList: [], members: new Map() };
    for (const part of node.types) {
      const partShape = resolveTypeNodeToShape(part, fileCtx, visiting);
      if (!partShape) return null;
      mergeShapes(combined, partShape);
    }
    return combined;
  }

  if (ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName)) {
    const refName = node.typeName.text;

    if (refName === "Omit" && node.typeArguments?.length === 2) {
      const base = resolveTypeNodeToShape(node.typeArguments[0], fileCtx, visiting);
      if (!base) return null;
      const out = cloneShape(base);
      const omitted = collectKeyNames(node.typeArguments[1], fileCtx, visiting);
      for (const k of omitted) out.members.delete(k);
      return out;
    }

    if (refName === "Pick" && node.typeArguments?.length === 2) {
      const base = resolveTypeNodeToShape(node.typeArguments[0], fileCtx, visiting);
      if (!base) return null;
      const kept = collectKeyNames(node.typeArguments[1], fileCtx, visiting);
      const out = { extendsList: [], members: new Map() };
      for (const [k, v] of base.members) {
        if (kept.has(k)) out.members.set(k, { ...v });
      }
      return out;
    }

    if (refName === "Partial" && node.typeArguments?.length === 1) {
      const base = resolveTypeNodeToShape(node.typeArguments[0], fileCtx, visiting);
      if (!base) return null;
      const out = cloneShape(base);
      for (const [k, v] of out.members) {
        out.members.set(k, { ...v, optional: true });
      }
      return out;
    }

    if (fileCtx.nativeAliases.has(refName)) {
      const nativeName = fileCtx.nativeAliases.get(refName);
      return extractNativeInterfaceShape(nativeName);
    }

    if (fileCtx.crossFileAliases.has(refName)) {
      const { targetDtsPath, importedName } = fileCtx.crossFileAliases.get(refName);
      const cached = resolvedShapesByFile.get(targetDtsPath)?.get(importedName);
      if (cached) return cloneShape(cached);
      const targetCtx = fileContexts.get(targetDtsPath);
      const targetDecl = targetCtx?.localTypeDecls.get(importedName);
      if (targetCtx && targetDecl) {
        const key = `${targetDtsPath}:${importedName}`;
        if (!visiting.has(key)) {
          const nextVisit = new Set(visiting);
          nextVisit.add(key);
          if (ts.isTypeAliasDeclaration(targetDecl)) {
            return resolveTypeNodeToShape(targetDecl.type, targetCtx, nextVisit);
          }
          if (ts.isInterfaceDeclaration(targetDecl)) {
            return resolveInterfaceDeclToShape(targetDecl, targetCtx, nextVisit);
          }
        }
      }
    }

    if (fileCtx.localTypeDecls.has(refName)) {
      const key = `${fileCtx.dtsPath}:${refName}`;
      if (visiting.has(key)) return null;
      const nextVisit = new Set(visiting);
      nextVisit.add(key);
      const localDecl = fileCtx.localTypeDecls.get(refName);
      if (ts.isTypeAliasDeclaration(localDecl)) {
        return resolveTypeNodeToShape(localDecl.type, fileCtx, nextVisit);
      }
      if (ts.isInterfaceDeclaration(localDecl)) {
        return resolveInterfaceDeclToShape(localDecl, fileCtx, nextVisit);
      }
    }
  }

  return null;
}

function resolveInterfaceDeclToShape(stmt, fileCtx, visiting = new Set()) {
  const combined = { extendsList: [], members: new Map() };
  let resolvedNativeHeritage = false;

  if (stmt.heritageClauses?.length) {
    const ext = stmt.heritageClauses.find((c) => c.token === ts.SyntaxKind.ExtendsKeyword);
    if (ext) {
      for (const expr of ext.types) {
        const exprText = fileCtx.text.slice(expr.getStart(), expr.end).trim();
        const refsNative = referencesNativeOrCrossAlias(expr, fileCtx);
        if (refsNative) {
          // Parse expression-with-type-arguments as a TypeReferenceNode equivalent
          const synthetic = ts.createSourceFile(
            "synth.d.ts",
            `type __T = ${exprText};`,
            ts.ScriptTarget.Latest,
            true,
          );
          const aliasStmt = synthetic.statements[0];
          if (ts.isTypeAliasDeclaration(aliasStmt)) {
            const shape = resolveTypeNodeToShape(aliasStmt.type, fileCtx, visiting);
            if (shape) {
              mergeShapes(combined, shape);
              resolvedNativeHeritage = true;
              continue;
            }
          }
        }
        combined.extendsList.push(cleanTypeExpressionText(exprText, fileCtx));
      }
    }
  }

  if (!resolvedNativeHeritage) return null;

  const ownMembers = extractMembersFromList(stmt.members, fileCtx.text, fileCtx);
  mergeShapes(combined, { extendsList: [], members: ownMembers });
  return combined;
}

function referencesNativeOrCrossAlias(node, fileCtx) {
  let found = false;
  function walk(n) {
    if (found) return;
    if (ts.isIdentifier(n)) {
      if (fileCtx.nativeAliases.has(n.text)) {
        const nativeName = fileCtx.nativeAliases.get(n.text);
        if (nativeInterfacesByName.has(nativeName)) {
          found = true;
          return;
        }
      }
      if (fileCtx.crossFileAliases.has(n.text)) {
        found = true;
        return;
      }
    }
    ts.forEachChild(n, walk);
  }
  walk(node);
  return found;
}

function formatInterfaceFromShape(name, typeParamsText, jsdoc, shape) {
  const extendsClause = shape.extendsList.length ? ` extends ${shape.extendsList.join(", ")}` : "";
  const lines = [];
  for (const member of shape.members.values()) {
    if (member.jsdoc) {
      for (const line of member.jsdoc.split("\n")) {
        lines.push(`  ${line.trim()}`);
      }
    }
    if (member.kind === "prop") {
      const ro = member.isReadonly ? "readonly " : "";
      const opt = member.optional ? "?" : "";
      lines.push(`  ${ro}${member.keyText}${opt}: ${member.typeText};`);
    } else if (member.kind === "method") {
      const opt = member.optional ? "?" : "";
      lines.push(`  ${member.keyText}${opt}${member.sigText};`);
    } else {
      lines.push(`  ${member.rawText}`);
    }
  }
  const body = `export interface ${name}${typeParamsText}${extendsClause} {\n${lines.join("\n")}\n}`;
  return jsdoc ? `${jsdoc}\n${body}` : body;
}

function formatTypeParams(stmt, sourceText) {
  if (!stmt.typeParameters?.length) return "";
  const params = stmt.typeParameters
    .map((tp) => sourceText.slice(tp.getStart(), tp.end).trim())
    .join(", ");
  return `<${params}>`;
}

// 1. Collect TSX-authored declarations from emitted .d.ts files (non-root first so
//    root's BaseTypeaheadProps can resolve ControlledBaseProps against search-menu.d.ts).
const rootIndexDtsPath = resolve(root, "src/index.d.ts");
const orderedDtsEntries = [...fileContexts.values()].sort((a, b) => {
  if (a.dtsPath === rootIndexDtsPath) return 1;
  if (b.dtsPath === rootIndexDtsPath) return -1;
  return a.dtsPath.localeCompare(b.dtsPath);
});

const tsxDeclarations = new Map();
const localHelperPool = new Map(); // name -> { fileCtx, stmt }

for (const fileCtx of orderedDtsEntries) {
  const { dtsPath, text, sf } = fileCtx;
  const isRootIndex = dtsPath === rootIndexDtsPath;
  const fileResolved = new Map();
  resolvedShapesByFile.set(dtsPath, fileResolved);

  for (const stmt of sf.statements) {
    const name = statementName(stmt);
    if (!name) continue;

    if (!isExported(stmt)) {
      if (
        (ts.isInterfaceDeclaration(stmt) || ts.isTypeAliasDeclaration(stmt)) &&
        !localHelperPool.has(name)
      ) {
        localHelperPool.set(name, { fileCtx, stmt });
      }
      continue;
    }

    // Track non-exported-from-root helper types (e.g. InstalledTablePlugin) in localHelperPool
    // so transitive closure can pull them in if referenced, while skipping internal helper
    // functions like orderedPlugins / observeTableEnd / resolveFilterOperator.
    if (!publicExportedNames.has(name)) {
      if (
        (ts.isInterfaceDeclaration(stmt) || ts.isTypeAliasDeclaration(stmt)) &&
        !localHelperPool.has(name)
      ) {
        localHelperPool.set(name, { fileCtx, stmt });
      }
      continue;
    }

    if (isRootIndex && name !== "BaseTypeaheadProps" && name !== "BaseTypeahead") continue;

    let emittedBlock = null;
    if (ts.isTypeAliasDeclaration(stmt) && referencesNativeOrCrossAlias(stmt.type, fileCtx)) {
      const shape = resolveTypeNodeToShape(stmt.type, fileCtx);
      if (shape && shape.members.size > 0) {
        fileResolved.set(name, shape);
        const jsdoc = sliceJsDocOnly(text, stmt);
        emittedBlock = formatInterfaceFromShape(
          name,
          formatTypeParams(stmt, text),
          jsdoc,
          shape,
        );
      }
    } else if (ts.isInterfaceDeclaration(stmt)) {
      const shape = resolveInterfaceDeclToShape(stmt, fileCtx);
      if (shape && shape.members.size > 0) {
        fileResolved.set(name, shape);
        const jsdoc = sliceJsDocOnly(text, stmt);
        emittedBlock = formatInterfaceFromShape(
          name,
          formatTypeParams(stmt, text),
          jsdoc,
          shape,
        );
      }
    }

    // Keep search-menu's resolved BaseTypeaheadProps in fileResolved for root, but only emit root's.
    if ((name === "BaseTypeaheadProps" || name === "BaseTypeahead") && !isRootIndex) continue;

    if (!emittedBlock) {
      emittedBlock = cleanTypeExpressionText(sliceWithLeadingComments(text, stmt), fileCtx);
    }

    if (!tsxDeclarations.has(name)) {
      tsxDeclarations.set(name, emittedBlock);
    }
  }
}

const forbiddenInternal = new Set([
  "NativeFunctionBridge",
  "AbortProbeBridge",
  "LanguageBridge",
  "NativeContentBridge",
  "NativeRendererBridge",
  "MarkdownDiagnostics",
  "NativeRouterLink",
  "NativeRouterLinkProps",
  "ComponentIconProvider",
  "ComponentIconProviderProps",
  "ThemeIconRequest",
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

const headerImports = [];
const outputBlocks = [];
const emittedNames = new Set();

function emitNativeByName(name) {
  const stmts = nativeStmtsByName.get(name);
  if (!stmts?.length) return;
  for (const stmt of stmts) {
    if (ts.isClassDeclaration(stmt) && nativeTypeExports.has(name) && !nativeValueExports.has(name)) {
      outputBlocks.push(classToInterfaceText(nativeDts, stmt));
    } else {
      outputBlocks.push(sliceWithLeadingComments(nativeDts, stmt));
    }
  }
  emittedNames.add(name);
}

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

for (const { alias, orig } of nativeTypeAliases) {
  if (forbiddenInternal.has(alias) || emittedNames.has(alias) || !emittedNames.has(orig)) continue;
  outputBlocks.push(`export type ${alias} = ${orig};`);
  emittedNames.add(alias);
}

for (const { alias, orig } of nativeValueAliases) {
  if (forbiddenInternal.has(alias) || emittedNames.has(alias) || !emittedNames.has(orig)) continue;
  outputBlocks.push(`export declare const ${alias}: typeof ${orig};`);
  emittedNames.add(alias);
}

// Fixed-point pass: emit any referenced local helper type (e.g. AlertDialogOptions,
// InstalledTablePlugin) or referenced native type (e.g. ISODateString, Table*Plugin,
// CheckIndicatorProps) so api.d.ts has zero dangling type references.
function collectReferencedTypeNames(code) {
  const refs = new Set();
  const sf = ts.createSourceFile("chunk.d.ts", code, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  function visit(node, scope) {
    let nextScope = scope;
    if ("typeParameters" in node && node.typeParameters?.length) {
      nextScope = new Set(scope);
      for (const tp of node.typeParameters) nextScope.add(tp.name.text);
    }
    if (ts.isMappedTypeNode(node) && node.typeParameter) {
      nextScope = new Set(scope);
      nextScope.add(node.typeParameter.name.text);
    }
    if (ts.isInferTypeNode(node) && node.typeParameter) {
      nextScope = new Set(scope);
      nextScope.add(node.typeParameter.name.text);
    }
    if (ts.isTypeReferenceNode(node)) {
      const tn = node.typeName;
      const rootName = ts.isIdentifier(tn)
        ? tn.text
        : ts.isQualifiedName(tn) && ts.isIdentifier(tn.left)
          ? tn.left.text
          : null;
      if (rootName && !nextScope.has(rootName)) refs.add(rootName);
    }
    if (ts.isExpressionWithTypeArguments(node) && ts.isIdentifier(node.expression)) {
      if (!nextScope.has(node.expression.text)) refs.add(node.expression.text);
    }
    ts.forEachChild(node, (child) => visit(child, nextScope));
  }
  visit(sf, new Set());
  return refs;
}

const pendingRefs = new Set();
for (const block of outputBlocks) {
  for (const ref of collectReferencedTypeNames(block)) pendingRefs.add(ref);
}

const visitedRefs = new Set();
while (pendingRefs.size > 0) {
  const [ref] = pendingRefs;
  pendingRefs.delete(ref);
  if (visitedRefs.has(ref) || emittedNames.has(ref) || forbiddenInternal.has(ref)) continue;
  visitedRefs.add(ref);

  let addedBlock = null;
  if (localHelperPool.has(ref)) {
    const { fileCtx, stmt } = localHelperPool.get(ref);
    let raw = cleanTypeExpressionText(sliceWithLeadingComments(fileCtx.text, stmt), fileCtx);
    if (!/^(\/\*\*[\s\S]*?\*\/\s*)?export\s/.test(raw)) {
      raw = raw.replace(/^(\/\*\*[\s\S]*?\*\/\s*)?/, "$1export ");
    }
    addedBlock = raw;
    outputBlocks.push(addedBlock);
    emittedNames.add(ref);
  } else if (nativeStmtsByName.has(ref)) {
    const stmts = nativeStmtsByName.get(ref);
    const isTypeDecl = stmts.every(
      (s) => ts.isInterfaceDeclaration(s) || ts.isTypeAliasDeclaration(s) || ts.isEnumDeclaration(s),
    );
    if (isTypeDecl) {
      const before = outputBlocks.length;
      emitNativeByName(ref);
      addedBlock = outputBlocks.slice(before).join("\n\n");
    }
  }

  if (addedBlock) {
    for (const nextRef of collectReferencedTypeNames(addedBlock)) {
      if (!visitedRefs.has(nextRef) && !emittedNames.has(nextRef)) {
        pendingRefs.add(nextRef);
      }
    }
  }
}

const finalDts = [
  "// Generated public Package Surface declarations for astryx-nsh.",
  ...headerImports,
  "",
  outputBlocks.join("\n\n"),
  "",
].join("\n");

writeFileSync(resolve(outputPath), finalDts);
