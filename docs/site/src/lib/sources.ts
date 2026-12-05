import { readFileSync } from "node:fs";
import { publicDir } from "astro:config/server";
import ts from "typescript";

const relatedProps = new Map([
  ["AppShell", ["AppShellMobileContext"]],
  ["Avatar", ["AvatarStatusDot"]],
  ["Breadcrumbs", ["BreadcrumbItem"]],
  ["ChatComposer", ["ChatComposerInput", "ChatComposerDrawer", "ChatSendButton", "ChatComposerTokenElement", "ChatTokenizedText"]],
  ["ChatLayout", ["ChatLayoutScrollButton", "ChatMessageList"]],
  ["ChatMessage", ["ChatMessageBubble", "ChatMessageMetadata"]],
  ["Collapsible", ["CollapsibleGroup"]],
  ["CommandPalette", ["CommandPaletteInput", "CommandPaletteList", "CommandPaletteGroup", "CommandPaletteItem", "CommandPaletteEmpty", "CommandPaletteFooter"]],
  ["Dialog", ["DialogHeader"]],
  ["Drawer", ["DrawerHeader"]],
  ["DropdownMenu", ["DropdownMenuItem", "DropdownMenuCheckboxItem", "DropdownMenuRadioGroup", "DropdownMenuRadioItem", "DropdownMenuGroup", "DropdownMenuDivider", "DropdownMenuSubMenu"]],
  ["Field", ["FieldLabel"]],
  ["Grid", ["GridSpan"]],
  ["Layout", ["LayoutHeader", "LayoutFooter", "LayoutPanel", "LayoutContent"]],
  ["Link", ["LinkProvider"]],
  ["List", ["ListItem"]],
  ["MetadataList", ["MetadataListItem"]],
  ["Outline", ["OutlineTarget"]],
  ["RadioList", ["RadioListItem"]],
  ["SegmentedControl", ["SegmentedControlItem"]],
  ["Selector", ["SelectorOption"]],
  ["SideNav", ["SideNavSection", "SideNavHeading", "SideNavItem", "SideNavCollapseButton"]],
  ["Stack", ["HStack", "VStack", "StackItem"]],
  ["TabList", ["Tab", "TabMenu", "TabPanel", "TabListContext"]],
  ["Table", ["TableHeader", "TableHeaderCell", "TableBody", "TableRow", "TableCell", "TableFooter", "TableContext", "TableSelectionToolbar"]],
  ["ToggleButton", ["ToggleButtonGroup"]],
  ["Typeahead", ["BaseTypeahead", "TypeaheadItem", "TypeaheadResultList"]],
]);

const relatedTypes = new Map([
  ["AppShell", ["MobileNavConfig", "AppShellMobileContextValue"]],
  ["Button", ["ButtonClickEvent"]],
  ["CheckboxInput", ["CheckboxChangeEvent", "CheckboxFocusEvent", "CheckboxValue"]],
  ["CommandPalette", ["CommandPaletteContextValue", "useCommandPaletteContext"]],
  ["Link", ["LinkifyPattern", "UseLinkifyOptions", "useLinkify", "useLinkComponent"]],
  ["List", ["Swipe", "CreateSwipeOptions", "createSwipe"]],
  ["PowerSearch", ["FieldDefinition", "InferData", "PowerSearchConfig", "PowerSearchFilter", "createPowerSearchConfig"]],
  ["TabList", ["TabMenuOption", "TabListState"]],
  ["Table", ["TableColumn", "TablePlugin"]],
  ["Tokenizer", ["TokenizerChange", "TokenizerHandle", "SearchSource"]],
  ["TreeList", ["TreeListItemData"]],
  ["Typeahead", ["SearchableItem", "SearchSource", "createStaticSource"]],
]);

let cachedDeclarations: Map<string, string[]> | null = null;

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

function sliceWithJsDoc(source: string, stmt: ts.Statement): string {
  const ranges = ts.getLeadingCommentRanges(source, stmt.pos) ?? [];
  const jsdoc = ranges.filter((r) => source.slice(r.pos, r.pos + 3) === "/**");
  const start = jsdoc.length ? jsdoc[0].pos : stmt.getStart();
  return source.slice(start, stmt.end).trim();
}

function loadApiDeclarations(api: string): Map<string, string[]> {
  if (cachedDeclarations) return cachedDeclarations;
  const sf = ts.createSourceFile("api.d.ts", api, ts.ScriptTarget.Latest, true, ts.ScriptKind.TS);
  const map = new Map<string, string[]>();
  for (const stmt of sf.statements) {
    const name = declarationName(stmt);
    if (!name) continue;
    const list = map.get(name) ?? [];
    list.push(sliceWithJsDoc(api, stmt));
    map.set(name, list);
  }
  cachedDeclarations = map;
  return map;
}

export function readSample(name: string) {
  return readFileSync(new URL(`samples/${name}`, publicDir), "utf8");
}

export function readComponentApi(component: string) {
  const api = readSample("api.d.ts");
  const declarations = loadApiDeclarations(api);
  const names = [
    ...[component, ...(relatedProps.get(component) ?? [])].map((name) => name + "Props"),
    ...(relatedTypes.get(component) ?? []),
  ];
  const blocks = names.flatMap((name) => declarations.get(name) ?? []);
  return (blocks.length ? blocks.join("\n\n") : api).trim();
}
