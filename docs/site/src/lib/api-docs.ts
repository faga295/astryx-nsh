import { readFileSync } from "node:fs";
import { publicDir, root } from "astro:config/server";
import ts from "typescript";

export interface PropDoc {
  name: string;
  type: string;
  resolvedValues?: string;
  required: boolean;
  defaultValue?: string;
  description: string;
}

export interface ApiInterfaceDoc {
  name: string;
  kind?: "interface" | "props";
  description?: string;
  extendsText?: string;
  props: PropDoc[];
}

export interface ApiDeclarationDoc {
  name: string;
  kind: string;
  code: string;
  signature?: string;
  description?: string;
}

export interface ComponentApiModel {
  tsxImport: string;
  rustImport: string;
  subpath?: string;
  interfaces: ApiInterfaceDoc[];
  helpers: ApiDeclarationDoc[];
  types: ApiDeclarationDoc[];
}

const relatedProps = new Map<string, string[]>([
  ["AppShell", ["AppShellMobileContext"]],
  ["Avatar", ["AvatarStatusDot"]],
  ["AvatarGroup", ["AvatarGroupOverflow"]],
  ["Breadcrumbs", ["BreadcrumbItem"]],
  [
    "ChatComposer",
    [
      "ChatComposerInput",
      "ChatComposerDrawer",
      "ChatSendButton",
      "ChatComposerTokenElement",
      "ChatTokenizedText",
    ],
  ],
  ["ChatLayout", ["ChatLayoutScrollButton", "ChatMessageList"]],
  ["ChatMessage", ["ChatMessageBubble", "ChatMessageMetadata"]],
  ["CheckboxList", ["CheckboxListItem"]],
  ["Collapsible", ["CollapsibleGroup"]],
  [
    "CommandPalette",
    [
      "CommandPaletteInput",
      "CommandPaletteList",
      "CommandPaletteGroup",
      "CommandPaletteItem",
      "CommandPaletteEmpty",
      "CommandPaletteFooter",
    ],
  ],
  ["Dialog", ["DialogHeader"]],
  ["Drawer", ["DrawerHeader"]],
  [
    "DropdownMenu",
    [
      "DropdownMenuItem",
      "DropdownMenuCheckboxItem",
      "DropdownMenuRadioGroup",
      "DropdownMenuRadioItem",
      "DropdownMenuGroup",
      "DropdownMenuDivider",
      "DropdownMenuSubMenu",
    ],
  ],
  ["Field", ["FieldLabel"]],
  ["Grid", ["GridSpan"]],
  ["InputGroup", ["InputGroupText"]],
  ["Layout", ["LayoutHeader", "LayoutFooter", "LayoutPanel", "LayoutContent"]],
  ["Lightbox", ["LightboxTrigger"]],
  ["Link", ["LinkProvider"]],
  ["List", ["ListItem"]],
  ["MetadataList", ["MetadataListItem"]],
  ["MobileNav", ["MobileNavToggle"]],
  ["NavHeadingMenu", ["NavHeadingMenuItem"]],
  ["Outline", ["OutlineTarget"]],
  ["RadioList", ["RadioListItem"]],
  ["SegmentedControl", ["SegmentedControlItem"]],
  ["Selector", ["SelectorOption"]],
  ["SideNav", ["SideNavSection", "SideNavHeading", "SideNavItem", "SideNavCollapseButton"]],
  ["Stack", ["HStack", "VStack", "StackItem"]],
  ["Stepper", ["Step"]],
  ["TabList", ["Tab", "TabMenu", "TabPanel", "TabListContext"]],
  [
    "Table",
    [
      "TableHeader",
      "TableHeaderCell",
      "TableBody",
      "TableRow",
      "TableCell",
      "TableFooter",
      "TableContext",
      "TableContextProvider",
      "TableSelectionToolbar",
    ],
  ],
  ["ToggleButton", ["ToggleButtonGroup"]],
  ["TopNav", ["TopNavHeading", "TopNavItem"]],
  ["TopNavMegaMenu", ["TopNavMegaMenuItem"]],
  ["Typeahead", ["BaseTypeahead", "TypeaheadItem", "TypeaheadResultList"]],
]);

// Root-exported helper functions/constants not owned by a dedicated subpath module.
const rootHelperExports = new Map<string, string[]>([
  ["Calendar", ["isSameDay", "isDateInRange", "getWeekNumber"]],
  [
    "CodeBlock",
    [
      "createCodeLanguage",
      "tokenTypes",
      "tokenize",
      "tokenizeAsync",
      "tokenizeStreaming",
      "flatTokensToLines",
      "SYNC_TOKENIZE_THRESHOLD",
    ],
  ],
  ["CodeDiff", ["splitUnifiedDiff"]],
  ["Link", ["sanitizeUrl", "validateUrl"]],
  ["List", ["createSwipe"]],
  [
    "SnapPaging",
    [
      "createSnapPaging",
      "nearestStop",
      "snapPages",
      "viewPages",
      "itemsSpan",
      "pageForRelease",
      "rowScale",
      "PAGING_ADVANCE_SPEED",
      "PAGING_VELOCITY_FLOOR",
      "PAGING_COMMIT_FRACTION",
      "PAGING_MAX_PAGES_FROM_START",
    ],
  ],
  ["createAnimator", ["createAnimator"]],
  ["createDragToSnapPoints", ["createDragToSnapPoints", "DEFAULT_FLICK_THRESHOLD"]],
  ["createPanGesture", ["createPanGesture"]],
  ["createReorderable", ["createReorderable"]],
  ["createSwipe", ["createSwipe"]],
  ["Outline", ["parseOutlineFromMarkdown", "useOutlineFromMarkdown"]],
  ["Pagination", ["generatePageRange"]],
  [
    "RichTextEditor",
    [
      "markdownToEditorStateJson",
      "editorStateJsonToMarkdown",
      "RICHTEXT_ICON_KEYS",
      "NEW_TAB_LINK_ATTRIBUTES",
      "DEFAULT_LINK_MATCHERS",
      "RichTextExtensionError",
      "createRichTextExtension",
      "RICHTEXT_PLUGIN_OFF",
    ],
  ],
  ["Tooltip", ["useTooltip"]],
]);

// Supporting types and explicit associations (subpath types are also auto-discovered).
const relatedTypes = new Map<string, string[]>([
  ["AlertDialog", ["AlertDialogOptions", "ImperativeAlertDialogReturn"]],
  ["AppShell", ["MobileNavConfig", "AppShellMobileContextValue"]],
  ["BaseTypeahead", ["SearchableItem", "SearchSource", "BaseTypeaheadMenu"]],
  ["Button", ["ButtonClickEvent"]],
  ["Calendar", ["CalendarHandle", "CalendarValue", "DateRange"]],
  ["Carousel", ["CarouselHandle"]],
  ["CheckIndicator", ["IndicatorProps", "IndicatorFamily", "IndicatorName", "CoreIndicatorName", "IndicatorRegistry"]],
  ["CheckboxIndicator", ["IndicatorProps", "IndicatorFamily", "IndicatorName", "CoreIndicatorName", "IndicatorRegistry"]],
  ["CheckboxInput", ["CheckboxChangeEvent", "CheckboxFocusEvent", "CheckboxValue"]],
  [
    "CodeBlock",
    [
      "CodeLanguage",
      "CodeLanguageToken",
      "CodeLanguageTokenize",
      "CreateCodeLanguageOptions",
      "SyntaxToken",
      "TokenLine",
    ],
  ],
  [
    "CodeDiff",
    [
      "CodeDiffChangeIndicator",
      "CodeDiffInlineHighlight",
      "CodeDiffLineRef",
      "CodeDiffSource",
      "CodeDiffViewMode",
      "UnifiedDiffFile",
    ],
  ],
  ["CommandPalette", ["CommandPaletteContextValue", "CommandPaletteOption"]],
  ["InternationalizationProvider", ["InternationalizationContextValue"]],
  ["LayerDepthProvider", ["LayerEscapeBehavior", "UseLayerDismissalOptions", "UseLayerDismissalReturn"]],
  [
    "LayerProvider",
    [
      "LayerContextValue",
      "LayerInset",
      "LayerToastConfig",
      "LayerEscapeBehavior",
      "UseLayerDismissalOptions",
      "UseLayerDismissalReturn",
    ],
  ],
  ["Lightbox", ["LightboxMedia", "UseLightboxOptions", "UseLightboxReturn"]],
  ["Link", ["LinkifyPattern", "UseLinkifyOptions"]],
  ["LinkProvider", ["LinkComponentType"]],
  ["List", ["Swipe", "CreateSwipeOptions"]],
  [
    "ListInput",
    [
      "ListInputChange",
      "ListInputChangeType",
      "ListInputColumn",
      "ListInputItem",
      "ListInputReorder",
      "ListInputReorderable",
    ],
  ],
  [
    "SnapPaging",
    [
      "SnapPaging",
      "SnapPagingOptions",
      "SnapPagingItem",
      "SnapPageMode",
      "SnapPages",
      "AnimatedValue",
    ],
  ],
  [
    "createAnimator",
    [
      "Animator",
      "AnimatorChannel",
      "AnimatorAnimateOptions",
      "AnimatorSnapshot",
      "AnimatorValues",
      "CreateAnimatorOptions",
      "AnimatedValue",
    ],
  ],
  [
    "createDragToSnapPoints",
    ["DragToSnapPoints", "DragToSnapPointsOptions", "SnapAxis"],
  ],
  [
    "createPanGesture",
    [
      "PanGesture",
      "PanGestureEvent",
      "PanGestureOptions",
      "PanGestureState",
      "PanPoint",
      "PanAxis",
    ],
  ],
  [
    "createReorderable",
    [
      "Reorderable",
      "ReorderableOptions",
      "ReorderHandleOptions",
      "ReorderKey",
      "ReorderMove",
      "ReorderPlacement",
      "ReorderRevealBehavior",
    ],
  ],
  [
    "createSwipe",
    [
      "Swipe",
      "CreateSwipeOptions",
      "SwipeAction",
      "SwipeActivateEvent",
      "ItemSwipeBehavior",
      "ItemSwipeActionVariant",
    ],
  ],
  ["MediaTheme", ["MediaThemeMode", "MediaThemeFallback"]],
  ["Outline", ["OutlineItem", "ParseOutlineFromMarkdownOptions"]],
  ["Pagination", ["PageRangeItem"]],
  ["PowerSearch", ["FieldDefinition", "InferData", "PowerSearchConfig", "PowerSearchFilter"]],
  ["RadioIndicator", ["IndicatorProps", "IndicatorFamily", "IndicatorName", "CoreIndicatorName", "IndicatorRegistry"]],
  [
    "RichTextEditor",
    [
      "RichTextEditorHandle",
      "LinkMatcher",
      "LinkMatcherMatch",
      "RichTextMarkdownExtension",
      "RichTextMarkdownPluginEntry",
      "ToolbarIconName",
    ],
  ],
  ["SyntaxTheme", ["SyntaxThemeInput", "SyntaxThemeDefinition"]],
  ["TabList", ["TabMenuOption", "TabListState"]],
  ["TabMenu", ["TabMenuOption"]],
  [
    "Table",
    [
      "TableColumn",
      "TablePlugin",
      "TableAccessibilityMode",
      "TableAccessibilityModule",
      "TablePluginAccessibility",
    ],
  ],
  ["Tokenizer", ["TokenizerChange", "TokenizerHandle", "SearchSource", "SearchableItem"]],
  [
    "Tooltip",
    [
      "TooltipClickTrigger",
      "UseTooltipOptions",
      "TooltipTriggerProps",
      "UseTooltipReturn",
    ],
  ],
  ["TreeList", ["TreeListItemData"]],
  ["Typeahead", ["SearchableItem", "SearchSource", "BaseTypeaheadMenu"]],
]);

// Map nsh.json subpath export specifiers to the component page that owns their exported helpers/types.
const subpathOwners: Record<string, string> = {
  "astryx-nsh/AlertDialog": "AlertDialog",
  "astryx-nsh/ChatDictation": "ChatDictationButton",
  "astryx-nsh/CommandPalette": "CommandPalette",
  "astryx-nsh/ComplexSelector": "ComplexSelector",
  "astryx-nsh/DateRangeInput": "DateRangeInput",
  "astryx-nsh/Indicator": "CheckboxIndicator",
  "astryx-nsh/InputGroup": "InputGroup",
  "astryx-nsh/i18n": "InternationalizationProvider",
  "astryx-nsh/Layer": "LayerProvider",
  "astryx-nsh/Lightbox": "Lightbox",
  "astryx-nsh/Link": "Link",
  "astryx-nsh/NavMenu": "NavHeadingMenu",
  "astryx-nsh/PowerSearch": "PowerSearch",
  "astryx-nsh/SyntaxTheme": "SyntaxTheme",
  "astryx-nsh/Table": "Table",
  "astryx-nsh/Typeahead": "Typeahead",
  "astryx-nsh/Tokenizer": "Tokenizer",
};

const subpathOverrides: Record<string, string> = {
  AlertDialog: "astryx-nsh/AlertDialog",
  ChatDictationButton: "astryx-nsh/ChatDictation",
  CheckIndicator: "astryx-nsh/Indicator",
  CheckboxIndicator: "astryx-nsh/Indicator",
  CommandPalette: "astryx-nsh/CommandPalette",
  CommandPaletteEmpty: "astryx-nsh/CommandPalette",
  CommandPaletteFooter: "astryx-nsh/CommandPalette",
  CommandPaletteGroup: "astryx-nsh/CommandPalette",
  CommandPaletteInput: "astryx-nsh/CommandPalette",
  CommandPaletteItem: "astryx-nsh/CommandPalette",
  CommandPaletteList: "astryx-nsh/CommandPalette",
  ComplexSelector: "astryx-nsh/ComplexSelector",
  DateRangeInput: "astryx-nsh/DateRangeInput",
  InputGroup: "astryx-nsh/InputGroup",
  InputGroupText: "astryx-nsh/InputGroup",
  InternationalizationProvider: "astryx-nsh/i18n",
  LayerDepthProvider: "astryx-nsh/Layer",
  LayerProvider: "astryx-nsh/Layer",
  Lightbox: "astryx-nsh/Lightbox",
  Link: "astryx-nsh/Link",
  LinkProvider: "astryx-nsh/Link",
  NavHeadingMenu: "astryx-nsh/NavMenu",
  NavHeadingMenuItem: "astryx-nsh/NavMenu",
  PowerSearch: "astryx-nsh/PowerSearch",
  RadioIndicator: "astryx-nsh/Indicator",
  SyntaxTheme: "astryx-nsh/SyntaxTheme",
  Table: "astryx-nsh/Table",
  TableBody: "astryx-nsh/Table",
  TableCell: "astryx-nsh/Table",
  TableFooter: "astryx-nsh/Table",
  TableHeader: "astryx-nsh/Table",
  TableHeaderCell: "astryx-nsh/Table",
  TableRow: "astryx-nsh/Table",
  TableSelectionToolbar: "astryx-nsh/Table",
  Tokenizer: "astryx-nsh/Tokenizer",
  Typeahead: "astryx-nsh/Typeahead",
  TypeaheadItem: "astryx-nsh/Typeahead",
};

const tsxSymbolOverrides: Record<string, string[]> = {
  AlertDialog: ["AlertDialog", "useImperativeAlertDialog"],
  ChatDictationButton: ["ChatDictationButton", "useChatDictation"],
  InputGroup: ["InputGroup", "InputGroupText"],
  InternationalizationProvider: ["InternationalizationProvider", "useLocale"],
  LayerDepthProvider: ["LayerDepthProvider", "useLayerDismissal"],
  LayerProvider: ["LayerProvider", "useLayer"],
  Lightbox: ["Lightbox", "useLightbox"],
  LinkProvider: ["LinkProvider", "useLinkComponent"],
  NavHeadingMenu: ["NavHeadingMenu", "NavHeadingMenuItem"],
  PowerSearch: ["PowerSearch", "createPowerSearchConfig"],
  SyntaxTheme: ["SyntaxTheme", "defineSyntaxTheme"],
  Typeahead: ["Typeahead", "createStaticSource"],
  SnapPaging: ["createSnapPaging"],
};

const rustSymbolOverrides: Record<string, string[]> = {
  LayerDepthProvider: ["layer_provider"],
  Stack: ["h_stack", "v_stack"],
  createAnimator: ["create_animator"],
  createDragToSnapPoints: ["create_drag_to_snap_points"],
  createPanGesture: ["create_pan_gesture"],
  createReorderable: ["create_reorderable"],
  createSwipe: ["create_swipe"],
  SnapPaging: ["SnapPaging", "create_snap_paging"],
};

interface ParsedApiIndex {
  source: string;
  statementsByName: Map<string, ts.Statement[]>;
  interfacesByName: Map<string, ts.InterfaceDeclaration>;
  typeAliasesByName: Map<string, ts.TypeAliasDeclaration>;
}

let cachedIndex: ParsedApiIndex | null = null;
let cachedManifestExports: Record<string, string> | null = null;
let cachedSubpathSymbols: Map<string, string[]> | null = null;
const cachedModuleExportSets = new Map<string, Set<string>>();

function loadModuleExportedNameSet(specifier: string): Set<string> {
  const cached = cachedModuleExportSets.get(specifier);
  if (cached) return cached;
  const relPath = loadManifestExports()[specifier];
  const names = relPath ? new Set(collectModuleExportedNames(relPath)) : new Set<string>();
  cachedModuleExportSets.set(specifier, names);
  return names;
}

function loadManifestExports(): Record<string, string> {
  if (cachedManifestExports) return cachedManifestExports;
  try {
    const manifest = JSON.parse(readFileSync(new URL("../../nsh.json", root), "utf8")) as {
      exports?: Record<string, string>;
    };
    cachedManifestExports = manifest.exports ?? { "astryx-nsh": "src/index.ts" };
  } catch {
    cachedManifestExports = { "astryx-nsh": "src/index.ts" };
  }
  return cachedManifestExports;
}

function declarationName(stmt: ts.Statement): string | null {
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

function hasExportModifier(stmt: ts.Statement): boolean {
  return Boolean(
    ts.canHaveModifiers(stmt) &&
      ts.getModifiers(stmt)?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword),
  );
}

function collectModuleExportedNames(relPath: string): string[] {
  let content: string;
  try {
    content = readFileSync(new URL(`../../${relPath}`, root), "utf8");
  } catch {
    return [];
  }
  const kind = relPath.endsWith(".tsx") ? ts.ScriptKind.TSX : ts.ScriptKind.TS;
  const sf = ts.createSourceFile(relPath, content, ts.ScriptTarget.Latest, true, kind);
  const names: string[] = [];
  const seen = new Set<string>();
  const add = (n: string) => {
    if (!seen.has(n)) {
      seen.add(n);
      names.push(n);
    }
  };

  for (const stmt of sf.statements) {
    if (ts.isExportDeclaration(stmt) && stmt.exportClause && ts.isNamedExports(stmt.exportClause)) {
      for (const el of stmt.exportClause.elements) {
        add(el.name.text);
      }
      continue;
    }
    if (hasExportModifier(stmt)) {
      const n = declarationName(stmt);
      if (n) add(n);
    }
  }
  return names;
}

function loadSubpathSymbolsByComponent(): Map<string, string[]> {
  if (cachedSubpathSymbols) return cachedSubpathSymbols;
  const exportsMap = loadManifestExports();
  const byComponent = new Map<string, string[]>();

  for (const [spec, componentId] of Object.entries(subpathOwners)) {
    const relPath = exportsMap[spec];
    if (!relPath) continue;
    let names = collectModuleExportedNames(relPath);
    // search-menu.tsx backs both Typeahead and Tokenizer; partition cleanly.
    if (spec === "astryx-nsh/Typeahead") {
      names = names.filter((n) => !n.startsWith("Tokenizer"));
    } else if (spec === "astryx-nsh/Tokenizer") {
      const shared = new Set([
        "createStaticSource",
        "SearchSource",
        "SearchableItem",
        "StaticSearchSource",
        "CreateStaticSourceOptions",
        "SearchContext",
      ]);
      names = names.filter((n) => n.startsWith("Tokenizer") || shared.has(n));
    }
    const existing = byComponent.get(componentId) ?? [];
    for (const n of names) {
      if (!existing.includes(n)) existing.push(n);
    }
    byComponent.set(componentId, existing);
  }

  cachedSubpathSymbols = byComponent;
  return byComponent;
}

function sliceWithJsDoc(source: string, stmt: ts.Statement): string {
  const ranges = ts.getLeadingCommentRanges(source, stmt.pos) ?? [];
  const jsdoc = ranges.filter((r) => source.slice(r.pos, r.pos + 3) === "/**");
  const start = jsdoc.length ? jsdoc[0].pos : stmt.getStart();
  return source.slice(start, stmt.end).trim();
}

function extractLeadingJsDoc(source: string, node: ts.Node): string {
  const ranges = ts.getLeadingCommentRanges(source, node.pos) ?? [];
  const jsdocs = ranges.filter((r) => source.slice(r.pos, r.pos + 3) === "/**");
  if (!jsdocs.length) return "";
  const raw = source.slice(jsdocs[jsdocs.length - 1].pos, jsdocs[jsdocs.length - 1].end);
  return raw
    .replace(/^\/\*\*\s*/, "")
    .replace(/\s*\*\/$/, "")
    .split("\n")
    .map((line) => line.replace(/^\s*\*\s?/, "").trim())
    .filter(Boolean)
    .join(" ");
}

function loadApiIndex(): ParsedApiIndex {
  if (cachedIndex) return cachedIndex;
  const source = readFileSync(new URL("samples/api.d.ts", publicDir), "utf8");
  const sf = ts.createSourceFile("api.d.ts", source, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);

  const statementsByName = new Map<string, ts.Statement[]>();
  const interfacesByName = new Map<string, ts.InterfaceDeclaration>();
  const typeAliasesByName = new Map<string, ts.TypeAliasDeclaration>();

  for (const stmt of sf.statements) {
    const name = declarationName(stmt);
    if (!name) continue;
    const stmts = statementsByName.get(name) ?? [];
    stmts.push(stmt);
    statementsByName.set(name, stmts);

    if (ts.isInterfaceDeclaration(stmt) && !interfacesByName.has(name)) {
      interfacesByName.set(name, stmt);
    } else if (ts.isTypeAliasDeclaration(stmt) && !typeAliasesByName.has(name)) {
      typeAliasesByName.set(name, stmt);
    }
  }

  cachedIndex = { source, statementsByName, interfacesByName, typeAliasesByName };
  return cachedIndex;
}

function compactWhitespace(value: string): string {
  return value.replace(/\s+/g, " ").trim();
}

function propertyNameText(name: ts.PropertyName, source: string): string {
  if (ts.isIdentifier(name) || ts.isStringLiteral(name) || ts.isNumericLiteral(name)) {
    return name.text;
  }
  return compactWhitespace(source.slice(name.getStart(), name.end));
}

function formatCappedUnion(values: string[], maxItems = 10): string {
  if (values.length <= maxItems) return values.join(" | ");
  const shown = values.slice(0, maxItems).join(" | ");
  return `${shown} | … (+${values.length - maxItems})`;
}

function resolveTypeNodeValues(
  node: ts.TypeNode,
  index: ParsedApiIndex,
  depth: number,
): string | undefined {
  if (depth > 4) return undefined;

  if (ts.isParenthesizedTypeNode(node)) {
    return resolveTypeNodeValues(node.type, index, depth + 1);
  }

  // keyof FooMap
  if (
    ts.isTypeOperatorNode(node) &&
    node.operator === ts.SyntaxKind.KeyOfKeyword &&
    ts.isTypeReferenceNode(node.type) &&
    ts.isIdentifier(node.type.typeName)
  ) {
    const mapIface = index.interfacesByName.get(node.type.typeName.text);
    if (mapIface) {
      const keys = mapIface.members
        .filter((m): m is ts.PropertySignature => ts.isPropertySignature(m))
        .map((m) => JSON.stringify(propertyNameText(m.name, index.source)));
      if (keys.length > 0) return formatCappedUnion(keys);
    }
    return undefined;
  }

  // Union of literals or nullable reference: e.g. ButtonSize | null
  if (ts.isUnionTypeNode(node)) {
    const nonNull = node.types.filter(
      (t) =>
        t.kind !== ts.SyntaxKind.NullKeyword &&
        t.kind !== ts.SyntaxKind.UndefinedKeyword &&
        !(ts.isLiteralTypeNode(t) && t.literal.kind === ts.SyntaxKind.NullKeyword),
    );
    if (nonNull.length === 1 && nonNull[0] !== node) {
      return resolveTypeNodeValues(nonNull[0], index, depth + 1);
    }
    const literals: string[] = [];
    for (const part of nonNull) {
      if (ts.isLiteralTypeNode(part)) {
        if (ts.isStringLiteral(part.literal)) {
          literals.push(JSON.stringify(part.literal.text));
        } else if (ts.isNumericLiteral(part.literal)) {
          literals.push(part.literal.text);
        } else if (
          part.literal.kind === ts.SyntaxKind.TrueKeyword ||
          part.literal.kind === ts.SyntaxKind.FalseKeyword
        ) {
          literals.push(part.literal.kind === ts.SyntaxKind.TrueKeyword ? "true" : "false");
        } else {
          return undefined;
        }
      } else if (part.kind === ts.SyntaxKind.BooleanKeyword) {
        literals.push("boolean");
      } else {
        return undefined;
      }
    }
    if (literals.length > 0) return formatCappedUnion(literals);
    return undefined;
  }

  // Named alias reference: e.g. ButtonVariant, ButtonSize, ChatComposerDensity
  if (ts.isTypeReferenceNode(node) && ts.isIdentifier(node.typeName)) {
    const alias = index.typeAliasesByName.get(node.typeName.text);
    if (alias) {
      return resolveTypeNodeValues(alias.type, index, depth + 1);
    }
  }

  return undefined;
}

function extractDefaultValue(description: string): string | undefined {
  const patterns = [
    /\b(?:Defaults to|defaulting to)\s+([^.;,]+)/i,
    /\bdefault(?:\s+is)?:\s*([^.;,]+)/i,
    /^([^.;,]{1,32})\s+by default\b/i,
    /\(default(?:s to)?\s+([^)]+)\)/i,
  ];
  for (const pattern of patterns) {
    const match = pattern.exec(description);
    if (match?.[1]) {
      return match[1].trim().replace(/^[`'"]+|[`'"]+$/g, "");
    }
  }
  return undefined;
}

function parseMemberList(members: readonly ts.TypeElement[], index: ParsedApiIndex): PropDoc[] {
  const props: PropDoc[] = [];
  for (const member of members) {
    if (ts.isPropertySignature(member)) {
      const propName = propertyNameText(member.name, index.source);
      if (propName.startsWith("__")) continue;
      const rawType = member.type
        ? compactWhitespace(index.source.slice(member.type.getStart(), member.type.end))
        : "unknown";
      const resolved = member.type ? resolveTypeNodeValues(member.type, index, 0) : undefined;
      const resolvedValues = resolved && resolved !== rawType ? resolved : undefined;
      const doc = extractLeadingJsDoc(index.source, member);
      const defaultValue = extractDefaultValue(doc);
      props.push({
        name: propName,
        type: rawType,
        resolvedValues,
        required: !member.questionToken,
        defaultValue,
        description: doc,
      });
    } else if (ts.isMethodSignature(member)) {
      const propName = propertyNameText(member.name, index.source);
      if (propName.startsWith("__")) continue;
      const params = member.parameters
        .map((p) => compactWhitespace(index.source.slice(p.getStart(), p.end)))
        .join(", ");
      const ret = member.type
        ? compactWhitespace(index.source.slice(member.type.getStart(), member.type.end))
        : "void";
      const doc = extractLeadingJsDoc(index.source, member);
      props.push({
        name: propName,
        type: `(${params}) => ${ret}`,
        required: !member.questionToken,
        description: doc,
      });
    }
  }
  return props;
}

function parseInterfaceDoc(stmt: ts.InterfaceDeclaration, index: ParsedApiIndex): ApiInterfaceDoc {
  const name = stmt.name.text;
  const description = extractLeadingJsDoc(index.source, stmt) || undefined;
  let extendsText: string | undefined;
  if (stmt.heritageClauses?.length) {
    const ext = stmt.heritageClauses.find((c) => c.token === ts.SyntaxKind.ExtendsKeyword);
    if (ext) {
      extendsText = ext.types
        .map((t) => compactWhitespace(index.source.slice(t.getStart(), t.end)))
        .join(", ");
    }
  }

  return { name, description, extendsText, props: parseMemberList(stmt.members, index) };
}

function collectTypeAliasMembers(node: ts.TypeNode, out: ts.TypeElement[]): void {
  if (ts.isParenthesizedTypeNode(node)) {
    collectTypeAliasMembers(node.type, out);
  } else if (ts.isTypeLiteralNode(node)) {
    out.push(...node.members);
  } else if (ts.isIntersectionTypeNode(node)) {
    for (const part of node.types) collectTypeAliasMembers(part, out);
  }
}

function parseTypeAliasInterfaceDoc(
  stmt: ts.TypeAliasDeclaration,
  index: ParsedApiIndex,
): ApiInterfaceDoc | null {
  if (ts.isTypeReferenceNode(stmt.type) && ts.isIdentifier(stmt.type.typeName)) {
    const targetName = stmt.type.typeName.text;
    const targetIface = index.interfacesByName.get(targetName);
    if (targetIface) {
      const targetDoc = parseInterfaceDoc(targetIface, index);
      const description = extractLeadingJsDoc(index.source, stmt) || targetDoc.description;
      return {
        name: stmt.name.text,
        description,
        extendsText: targetName,
        props: targetDoc.props,
      };
    }
  }
  const members: ts.TypeElement[] = [];
  collectTypeAliasMembers(stmt.type, members);
  const props = parseMemberList(members, index);
  if (props.length === 0) return null;
  const description = extractLeadingJsDoc(index.source, stmt) || undefined;
  return { name: stmt.name.text, description, props };
}

function statementKindLabel(stmt: ts.Statement): string {
  if (ts.isInterfaceDeclaration(stmt)) return "interface";
  if (ts.isTypeAliasDeclaration(stmt)) return "type";
  if (ts.isFunctionDeclaration(stmt)) return "function";
  if (ts.isClassDeclaration(stmt)) return "class";
  if (ts.isEnumDeclaration(stmt)) return "enum";
  if (ts.isVariableStatement(stmt)) return "const";
  return "declaration";
}

function extractHelperSignature(stmt: ts.Statement, source: string): string {
  if (ts.isFunctionDeclaration(stmt)) {
    const typeParams = stmt.typeParameters?.length
      ? `<${stmt.typeParameters.map((tp) => compactWhitespace(source.slice(tp.getStart(), tp.end))).join(", ")}>`
      : "";
    const params = stmt.parameters
      .map((p) => compactWhitespace(source.slice(p.getStart(), p.end)))
      .join(", ");
    const ret = stmt.type
      ? compactWhitespace(source.slice(stmt.type.getStart(), stmt.type.end))
      : "void";
    return `${typeParams}(${params}) => ${ret}`;
  }
  if (ts.isVariableStatement(stmt)) {
    const decl = stmt.declarationList.declarations[0];
    if (decl?.type) {
      return compactWhitespace(source.slice(decl.type.getStart(), decl.type.end));
    }
  }
  return compactWhitespace(source.slice(stmt.getStart(), stmt.end));
}

function isHelperStatement(stmt: ts.Statement): boolean {
  return ts.isFunctionDeclaration(stmt) || ts.isVariableStatement(stmt);
}

function isComponentRenderSymbol(
  name: string,
  componentId: string,
  ownedComponentNames: Set<string>,
  index: ParsedApiIndex,
): boolean {
  if (/^[A-Z]/.test(name)) {
    if (name === componentId || ownedComponentNames.has(name)) return true;
    const propsName = `${name}Props`;
    if (
      index.interfacesByName.has(propsName) ||
      index.typeAliasesByName.has(propsName) ||
      name.endsWith("Provider")
    ) {
      return true;
    }
  }
  return false;
}

function toSnakeCase(id: string): string {
  return id
    .replace(/([a-z0-9])([A-Z])/g, "$1_$2")
    .replace(/([A-Z]+)([A-Z][a-z])/g, "$1_$2")
    .toLowerCase();
}

function resolveSubpath(componentId: string): string | undefined {
  const exportsMap = loadManifestExports();
  const preferred = subpathOverrides[componentId];
  return preferred && preferred in exportsMap ? preferred : undefined;
}

function buildTsxImport(componentId: string, subpath?: string): string {
  const specifier = subpath ?? "astryx-nsh";
  const symbols = tsxSymbolOverrides[componentId] ?? [componentId];
  return `import { ${symbols.join(", ")} } from "${specifier}";`;
}

function buildRustImport(componentId: string): string {
  const symbols = rustSymbolOverrides[componentId] ?? [toSnakeCase(componentId)];
  if (symbols.length === 1) {
    return `use astryx_nsh::${symbols[0]};`;
  }
  return `use astryx_nsh::{${symbols.join(", ")}};`;
}

export function getComponentApiModel(componentId: string): ComponentApiModel {
  const index = loadApiIndex();
  const subpath = resolveSubpath(componentId);
  const advertisedExports = loadModuleExportedNameSet(subpath ?? "astryx-nsh");
  const ownedComponents = [componentId, ...(relatedProps.get(componentId) ?? [])];
  const ownedComponentSet = new Set(ownedComponents);
  const propsNames = ownedComponents.map((name) => `${name}Props`);

  const interfaces: ApiInterfaceDoc[] = [];
  const helpers: ApiDeclarationDoc[] = [];
  const types: ApiDeclarationDoc[] = [];
  const seen = new Set<string>();

  for (let i = 0; i < propsNames.length; i += 1) {
    const name = propsNames[i];
    const ownerName = ownedComponents[i];
    if (seen.has(name)) continue;
    const stmts = index.statementsByName.get(name);
    if (!stmts?.length) continue;
    seen.add(name);
    const isExportedName = advertisedExports.has(name);
    for (const stmt of stmts) {
      if (ts.isInterfaceDeclaration(stmt)) {
        const parsed = parseInterfaceDoc(stmt, index);
        interfaces.push(
          isExportedName
            ? parsed
            : { ...parsed, name: ownerName, kind: "props", extendsText: undefined },
        );
      } else if (ts.isTypeAliasDeclaration(stmt)) {
        const parsed = parseTypeAliasInterfaceDoc(stmt, index);
        if (parsed) {
          interfaces.push(
            isExportedName
              ? parsed
              : { ...parsed, name: ownerName, kind: "props", extendsText: undefined },
          );
        } else if (isExportedName) {
          types.push({
            name,
            kind: statementKindLabel(stmt),
            code: sliceWithJsDoc(index.source, stmt),
            description: extractLeadingJsDoc(index.source, stmt) || undefined,
          });
        }
      } else if (isExportedName) {
        types.push({
          name,
          kind: statementKindLabel(stmt),
          code: sliceWithJsDoc(index.source, stmt),
          description: extractLeadingJsDoc(index.source, stmt) || undefined,
        });
      }
    }
  }

  if (interfaces.length === 0) {
    const componentStmts = index.statementsByName.get(componentId) ?? [];
    for (const stmt of componentStmts) {
      if (ts.isFunctionDeclaration(stmt) && stmt.parameters.length > 0) {
        const paramType = stmt.parameters[0].type;
        if (paramType && ts.isTypeLiteralNode(paramType)) {
          const props = parseMemberList(paramType.members, index);
          if (props.length > 0) {
            interfaces.push({
              name: componentId,
              kind: "props",
              description: extractLeadingJsDoc(index.source, stmt) || undefined,
              props,
            });
            break;
          }
        }
      }
    }
  }

  const subpathSymbols = loadSubpathSymbolsByComponent().get(componentId) ?? [];
  const extraNames = [
    ...(rootHelperExports.get(componentId) ?? []),
    ...(relatedTypes.get(componentId) ?? []),
    ...subpathSymbols,
  ];

  const fnHelpers: ApiDeclarationDoc[] = [];
  const constHelpers: ApiDeclarationDoc[] = [];

  for (const name of extraNames) {
    if (seen.has(name)) continue;
    const stmts = index.statementsByName.get(name);
    if (!stmts?.length) continue;
    seen.add(name);

    const primary = stmts[0];
    if (isHelperStatement(primary)) {
      if (isComponentRenderSymbol(name, componentId, ownedComponentSet, index)) continue;
      const code = stmts.map((s) => sliceWithJsDoc(index.source, s)).join("\n");
      const description =
        stmts.map((s) => extractLeadingJsDoc(index.source, s)).find(Boolean) || undefined;
      const doc: ApiDeclarationDoc = {
        name,
        kind: statementKindLabel(primary),
        code,
        signature: extractHelperSignature(primary, index.source),
        description,
      };
      if (ts.isFunctionDeclaration(primary)) fnHelpers.push(doc);
      else constHelpers.push(doc);
    } else if (ts.isInterfaceDeclaration(primary) && primary.members.length > 0 && name.endsWith("Props")) {
      interfaces.push(parseInterfaceDoc(primary, index));
    } else {
      const code = stmts.map((s) => sliceWithJsDoc(index.source, s)).join("\n");
      const description =
        stmts.map((s) => extractLeadingJsDoc(index.source, s)).find(Boolean) || undefined;
      types.push({
        name,
        kind: statementKindLabel(primary),
        code,
        description,
      });
    }
  }

  helpers.push(...fnHelpers, ...constHelpers);

  return {
    tsxImport: buildTsxImport(componentId, subpath),
    rustImport: buildRustImport(componentId),
    subpath,
    interfaces,
    helpers,
    types,
  };
}
