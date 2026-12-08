export type HighlightLang = "tsx" | "ts" | "rust" | "sh" | "json";

export function escapeHtml(text: string): string {
  return text
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;")
    .replace(/'/g, "&#39;");
}

function span(cls: string, raw: string): string {
  return `<span class="${cls}">${escapeHtml(raw)}</span>`;
}

const TS_KEYWORDS = new Set([
  "as",
  "async",
  "await",
  "break",
  "case",
  "catch",
  "class",
  "const",
  "continue",
  "declare",
  "default",
  "delete",
  "do",
  "else",
  "enum",
  "export",
  "extends",
  "finally",
  "for",
  "from",
  "function",
  "get",
  "if",
  "implements",
  "import",
  "in",
  "infer",
  "instanceof",
  "interface",
  "is",
  "keyof",
  "let",
  "namespace",
  "new",
  "of",
  "private",
  "protected",
  "public",
  "readonly",
  "return",
  "set",
  "static",
  "switch",
  "this",
  "throw",
  "try",
  "type",
  "typeof",
  "var",
  "void",
  "while",
  "yield",
  "string",
  "number",
  "boolean",
  "unknown",
  "never",
  "any",
  "object",
  "symbol",
  "bigint",
]);

const TS_LITERALS = new Set(["true", "false", "null", "undefined", "NaN", "Infinity"]);

const RUST_KEYWORDS = new Set([
  "as",
  "async",
  "await",
  "break",
  "const",
  "continue",
  "crate",
  "dyn",
  "else",
  "enum",
  "extern",
  "fn",
  "for",
  "if",
  "impl",
  "in",
  "let",
  "loop",
  "match",
  "mod",
  "move",
  "mut",
  "pub",
  "ref",
  "return",
  "self",
  "Self",
  "static",
  "struct",
  "super",
  "trait",
  "type",
  "unsafe",
  "use",
  "where",
  "while",
  "bool",
  "char",
  "str",
  "u8",
  "u16",
  "u32",
  "u64",
  "u128",
  "usize",
  "i8",
  "i16",
  "i32",
  "i64",
  "i128",
  "isize",
  "f32",
  "f64",
]);

const RUST_LITERALS = new Set(["true", "false", "Some", "None", "Ok", "Err"]);

const SH_COMMANDS = new Set([
  "bun",
  "cargo",
  "cd",
  "cp",
  "curl",
  "echo",
  "export",
  "git",
  "mkdir",
  "nsh",
  "npm",
  "npx",
  "pnpm",
  "python3",
  "rm",
  "rustup",
  "sh",
  "bash",
]);

function highlightTsLike(code: string, jsx: boolean): string {
  const out: string[] = [];
  let i = 0;
  const len = code.length;

  while (i < len) {
    const ch = code[i];
    const next = code[i + 1];

    // Line comment
    if (ch === "/" && next === "/") {
      const end = code.indexOf("\n", i);
      const slice = end === -1 ? code.slice(i) : code.slice(i, end);
      out.push(span("tok-cmt", slice));
      i += slice.length;
      continue;
    }

    // Block comment
    if (ch === "/" && next === "*") {
      const end = code.indexOf("*/", i + 2);
      const slice = end === -1 ? code.slice(i) : code.slice(i, end + 2);
      out.push(span("tok-cmt", slice));
      i += slice.length;
      continue;
    }

    // Strings & template literals
    if (ch === '"' || ch === "'" || ch === "`") {
      const quote = ch;
      let j = i + 1;
      while (j < len) {
        if (code[j] === "\\") {
          j += 2;
          continue;
        }
        if (code[j] === quote) {
          j += 1;
          break;
        }
        j += 1;
      }
      out.push(span("tok-str", code.slice(i, j)));
      i = j;
      continue;
    }

    // JSX tags: <Tag or </Tag
    if (jsx && ch === "<") {
      const m = /^<\/?([A-Za-z][A-Za-z0-9_.-]*)/.exec(code.slice(i));
      if (m) {
        const prefix = code[i + 1] === "/" ? "</" : "<";
        out.push(span("tok-punc", prefix));
        out.push(span("tok-tag", m[1]));
        i += prefix.length + m[1].length;
        continue;
      }
    }

    // Numbers
    if (/[0-9]/.test(ch) && (i === 0 || !/[A-Za-z0-9_$]/.test(code[i - 1]))) {
      const m = /^(?:0x[0-9a-fA-F_]+|0b[01_]+|0o[0-7_]+|[0-9][0-9_]*(?:\.[0-9_]+)?(?:[eE][+-]?[0-9_]+)?)/.exec(
        code.slice(i),
      );
      if (m) {
        out.push(span("tok-num", m[0]));
        i += m[0].length;
        continue;
      }
    }

    // Identifiers
    if (/[A-Za-z_$]/.test(ch)) {
      const m = /^[A-Za-z_$][A-Za-z0-9_$]*/.exec(code.slice(i));
      if (m) {
        const word = m[0];
        const after = code[i + word.length] ?? "";
        const afterTrim = code.slice(i + word.length).match(/^\s*([:=(?])/)?.[1] ?? "";
        if (TS_KEYWORDS.has(word)) {
          out.push(span("tok-kw", word));
        } else if (TS_LITERALS.has(word)) {
          out.push(span("tok-num", word));
        } else if (after === "(") {
          out.push(span("tok-fn", word));
        } else if (
          (jsx && after === "=") ||
          (afterTrim === ":" && (i === 0 || /[\s{,;(]/.test(code[i - 1]))) ||
          (after === "?" && code[i + word.length + 1] === ":")
        ) {
          out.push(span("tok-prop", word));
        } else if (/^[A-Z]/.test(word)) {
          out.push(span("tok-kw", word));
        } else {
          out.push(escapeHtml(word));
        }
        i += word.length;
        continue;
      }
    }

    // Punctuation & operators
    if (/[{}()[\].,;:?!|=<>+\-*/&^~]/.test(ch)) {
      const m = /^(?:=>|===|!==|==|!=|<=|>=|\|\||&&|\?\?|\.\.\.|[{}()[\].,;:?!|=<>+\-*/&^~])/.exec(
        code.slice(i),
      );
      if (m) {
        out.push(span("tok-punc", m[0]));
        i += m[0].length;
        continue;
      }
    }

    out.push(escapeHtml(ch));
    i += 1;
  }

  return out.join("");
}

function highlightRust(code: string): string {
  const out: string[] = [];
  let i = 0;
  const len = code.length;

  while (i < len) {
    const ch = code[i];
    const next = code[i + 1];

    // Line comment
    if (ch === "/" && next === "/") {
      const end = code.indexOf("\n", i);
      const slice = end === -1 ? code.slice(i) : code.slice(i, end);
      out.push(span("tok-cmt", slice));
      i += slice.length;
      continue;
    }

    // Block comment
    if (ch === "/" && next === "*") {
      const end = code.indexOf("*/", i + 2);
      const slice = end === -1 ? code.slice(i) : code.slice(i, end + 2);
      out.push(span("tok-cmt", slice));
      i += slice.length;
      continue;
    }

    // Attributes #[...]
    if (ch === "#" && (next === "[" || (next === "!" && code[i + 2] === "["))) {
      const end = code.indexOf("]", i);
      const slice = end === -1 ? code.slice(i) : code.slice(i, end + 1);
      out.push(span("tok-prop", slice));
      i += slice.length;
      continue;
    }

    // Raw string r#"..."#
    if (ch === "r" && (next === '"' || next === "#")) {
      const m = /^r(#*)"/.exec(code.slice(i));
      if (m) {
        const closing = '"' + m[1];
        const end = code.indexOf(closing, i + m[0].length);
        const slice = end === -1 ? code.slice(i) : code.slice(i, end + closing.length);
        out.push(span("tok-str", slice));
        i += slice.length;
        continue;
      }
    }

    // Double-quoted string
    if (ch === '"') {
      let j = i + 1;
      while (j < len) {
        if (code[j] === "\\") {
          j += 2;
          continue;
        }
        if (code[j] === '"') {
          j += 1;
          break;
        }
        j += 1;
      }
      out.push(span("tok-str", code.slice(i, j)));
      i = j;
      continue;
    }

    // Char literal or lifetime
    if (ch === "'") {
      const charMatch = /^'(?:\\.|[^'\\])'/.exec(code.slice(i));
      if (charMatch) {
        out.push(span("tok-str", charMatch[0]));
        i += charMatch[0].length;
        continue;
      }
      const lifeMatch = /^'[A-Za-z_][A-Za-z0-9_]*/.exec(code.slice(i));
      if (lifeMatch) {
        out.push(span("tok-prop", lifeMatch[0]));
        i += lifeMatch[0].length;
        continue;
      }
    }

    // Numbers
    if (/[0-9]/.test(ch) && (i === 0 || !/[A-Za-z0-9_]/.test(code[i - 1]))) {
      const m = /^(?:0x[0-9a-fA-F_]+|0b[01_]+|0o[0-7_]+|[0-9][0-9_]*(?:\.[0-9_]*)?)(?:_?(?:u8|u16|u32|u64|u128|usize|i8|i16|i32|i64|i128|isize|f32|f64))?/.exec(
        code.slice(i),
      );
      if (m) {
        out.push(span("tok-num", m[0]));
        i += m[0].length;
        continue;
      }
    }

    // Raw identifier r#type
    if (ch === "r" && next === "#" && /[A-Za-z_]/.test(code[i + 2] ?? "")) {
      const m = /^r#[A-Za-z_][A-Za-z0-9_]*/.exec(code.slice(i));
      if (m) {
        out.push(span("tok-prop", m[0]));
        i += m[0].length;
        continue;
      }
    }

    // Identifiers
    if (/[A-Za-z_]/.test(ch)) {
      const m = /^[A-Za-z_][A-Za-z0-9_]*/.exec(code.slice(i));
      if (m) {
        const word = m[0];
        const after = code[i + word.length] ?? "";
        if (RUST_KEYWORDS.has(word)) {
          out.push(span("tok-kw", word));
        } else if (RUST_LITERALS.has(word)) {
          out.push(span("tok-num", word));
        } else if (after === "!" && (code[i + word.length + 1] === "(" || code[i + word.length + 1] === "[")) {
          out.push(span("tok-fn", word + "!"));
          i += word.length + 1;
          continue;
        } else if (after === "(") {
          out.push(span("tok-fn", word));
        } else if (/^[A-Z]/.test(word)) {
          out.push(span("tok-kw", word));
        } else if (after === ":" && code[i + word.length + 1] !== ":") {
          out.push(span("tok-prop", word));
        } else {
          out.push(escapeHtml(word));
        }
        i += word.length;
        continue;
      }
    }

    // Punctuation & operators
    if (/[{}()[\].,;:?!|=<>+\-*/&^~]/.test(ch)) {
      const m = /^(?:::|->|=>|\.\.=|\.\.|==|!=|<=|>=|\|\||&&|[{}()[\].,;:?!|=<>+\-*/&^~])/.exec(
        code.slice(i),
      );
      if (m) {
        out.push(span("tok-punc", m[0]));
        i += m[0].length;
        continue;
      }
    }

    out.push(escapeHtml(ch));
    i += 1;
  }

  return out.join("");
}

function highlightJson(code: string): string {
  const out: string[] = [];
  let i = 0;
  const len = code.length;

  while (i < len) {
    const ch = code[i];
    if (ch === '"') {
      let j = i + 1;
      while (j < len) {
        if (code[j] === "\\") {
          j += 2;
          continue;
        }
        if (code[j] === '"') {
          j += 1;
          break;
        }
        j += 1;
      }
      const slice = code.slice(i, j);
      const rest = code.slice(j).trimStart();
      out.push(span(rest.startsWith(":") ? "tok-prop" : "tok-str", slice));
      i = j;
      continue;
    }

    const numMatch = /^-?[0-9]+(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/.exec(code.slice(i));
    if (numMatch && (i === 0 || /[\s,:\[{]/.test(code[i - 1]))) {
      out.push(span("tok-num", numMatch[0]));
      i += numMatch[0].length;
      continue;
    }

    const litMatch = /^(?:true|false|null)\b/.exec(code.slice(i));
    if (litMatch) {
      out.push(span("tok-kw", litMatch[0]));
      i += litMatch[0].length;
      continue;
    }

    if (/[{}[\],:]/.test(ch)) {
      out.push(span("tok-punc", ch));
      i += 1;
      continue;
    }

    out.push(escapeHtml(ch));
    i += 1;
  }

  return out.join("");
}

function highlightShell(code: string): string {
  return code
    .split("\n")
    .map((line) => {
      const trimmed = line.trimStart();
      if (trimmed.startsWith("#")) return span("tok-cmt", line);
      const out: string[] = [];
      let i = 0;
      let isFirstToken = true;
      while (i < line.length) {
        const ch = line[i];
        if (/\s/.test(ch)) {
          out.push(ch);
          i += 1;
          continue;
        }
        if (ch === '"' || ch === "'") {
          const q = ch;
          let j = i + 1;
          while (j < line.length && line[j] !== q) {
            if (line[j] === "\\") j += 2;
            else j += 1;
          }
          if (j < line.length) j += 1;
          out.push(span("tok-str", line.slice(i, j)));
          i = j;
          isFirstToken = false;
          continue;
        }
        let j = i;
        while (j < line.length && !/\s/.test(line[j])) j += 1;
        const tok = line.slice(i, j);
        if (isFirstToken && (SH_COMMANDS.has(tok) || tok.startsWith("./"))) {
          out.push(span("tok-fn", tok));
        } else if (tok.startsWith("-")) {
          out.push(span("tok-prop", tok));
        } else if (/^[0-9]+$/.test(tok)) {
          out.push(span("tok-num", tok));
        } else {
          out.push(escapeHtml(tok));
        }
        i = j;
        isFirstToken = false;
      }
      return out.join("");
    })
    .join("\n");
}

export function highlightCode(code: string, lang: HighlightLang): string {
  switch (lang) {
    case "tsx":
      return highlightTsLike(code, true);
    case "ts":
      return highlightTsLike(code, false);
    case "rust":
      return highlightRust(code);
    case "json":
      return highlightJson(code);
    case "sh":
      return highlightShell(code);
  }
}

const KEYBOARD_TOKEN_RE =
  /(?<![A-Za-z0-9_])(Shift\+回车|Shift\+Tab|Cmd\+K|Ctrl\+K|Page Up|Page Down|PageUp|PageDown|ArrowUp|ArrowDown|ArrowLeft|ArrowRight|Escape|Return|Enter|Space|Tab|Home|End|Backspace|Esc)(?![A-Za-z0-9_])|(向上方向键|向下方向键|向左方向键|向右方向键|左右方向键|上下方向键|左方向键|右方向键|上方向键|下方向键|方向键|空格键|空格|回车键|回车|退格键|退格)/g;

export function formatKeyboardHtml(text: string): string {
  let out = "";
  let lastIndex = 0;
  KEYBOARD_TOKEN_RE.lastIndex = 0;

  for (const match of text.matchAll(KEYBOARD_TOKEN_RE)) {
    const start = match.index ?? 0;
    const token = match[0];
    if (start > lastIndex) {
      out += formatInlineCodeHtml(text.slice(lastIndex, start));
    }
    out += `<kbd>${escapeHtml(token)}</kbd>`;
    lastIndex = start + token.length;
  }

  if (lastIndex < text.length) {
    out += formatInlineCodeHtml(text.slice(lastIndex));
  }
  return out;
}

const EXCLUDED_CAMEL_IDENTIFIERS = new Set(["macOS", "iOS", "iPadOS", "watchOS", "tvOS", "eBay"]);

const AUTO_INLINE_CODE_RE =
  /(?<![A-Za-z0-9_])(\.[a-z_][a-zA-Z0-9_]*\([^()\n]*\))(?![A-Za-z0-9_])|(?<![A-Za-z0-9_/.-])([a-zA-Z][a-zA-Z0-9_-]*=(?:"[^"\n]*"|'[^'\n]*')|astryx-nsh(?:\/[A-Za-z0-9_-]+)?|astryx-[a-z0-9{}-]+|(?:CallbackProp|SyncCallbackProp|NodeContent|ButtonVariant)::[A-Za-z0-9_]+|(?:[a-zA-Z_][a-zA-Z0-9_]*\.)+[a-zA-Z_][a-zA-Z0-9_]*\([^()\n]*\)|[a-z][a-zA-Z0-9_]*\([^()\n]*\)|[a-z][a-z0-9]*[A-Z][a-zA-Z0-9]*|[a-z][a-z0-9]*_[a-z0-9_]+)(?![A-Za-z0-9_])/g;

function highlightPlainInlineSegment(segment: string): string {
  let out = "";
  let lastIndex = 0;
  AUTO_INLINE_CODE_RE.lastIndex = 0;

  for (const match of segment.matchAll(AUTO_INLINE_CODE_RE)) {
    const start = match.index ?? 0;
    const token = match[0];
    if (start > lastIndex) {
      out += escapeHtml(segment.slice(lastIndex, start));
    }
    if (EXCLUDED_CAMEL_IDENTIFIERS.has(token)) {
      out += escapeHtml(token);
    } else {
      out += `<code class="inline-code">${escapeHtml(token)}</code>`;
    }
    lastIndex = start + token.length;
  }

  if (lastIndex < segment.length) {
    out += escapeHtml(segment.slice(lastIndex));
  }
  return out;
}

const MARKUP_TOKEN_RE = /`([^`\n]+)`|\*\*([^*\n]+)\*\*/g;

export function formatInlineCodeHtml(text: string): string {
  let out = "";
  let lastIndex = 0;
  MARKUP_TOKEN_RE.lastIndex = 0;

  for (const match of text.matchAll(MARKUP_TOKEN_RE)) {
    const start = match.index ?? 0;
    if (start > lastIndex) {
      out += highlightPlainInlineSegment(text.slice(lastIndex, start));
    }
    if (match[1] !== undefined) {
      out += `<code class="inline-code">${escapeHtml(match[1])}</code>`;
    } else if (match[2] !== undefined) {
      out += `<strong>${escapeHtml(match[2])}</strong>`;
    }
    lastIndex = start + match[0].length;
  }

  if (lastIndex < text.length) {
    out += highlightPlainInlineSegment(text.slice(lastIndex));
  }
  return out;
}
