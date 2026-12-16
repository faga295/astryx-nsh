import { root } from "astro:config/server";
import { guides, loadCatalog, type ComponentDoc } from "./catalog";

export { guides, type ComponentDoc };
export const locales = ["zh", "en"] as const;
export type Locale = (typeof locales)[number];

export const components = loadCatalog(root);
export const pages = [...components, ...Object.values(guides)];
export type Page = (typeof pages)[number];

export const samples = Array.from(new Set(["Blank", ...components.map(({ id }) => id), "Theme"]));

export function pagePath(locale: Locale, slug: string) {
  return (locale === "en" ? "en/" : "") + slug;
}

export type ComponentNavNode =
  | { kind: "item"; entry: ComponentDoc }
  | {
      kind: "group";
      id: string;
      label: string;
      labelZh: string;
      entries: ComponentDoc[];
      trailing?: boolean;
    };

export interface ComponentGroupInfo {
  id: string;
  label: string;
  labelZh: string;
}

export function groupLabel(group: Pick<ComponentGroupInfo, "label" | "labelZh">, locale: Locale): string {
  return locale === "zh" ? group.labelZh : group.label;
}

/**
 * Component families mirroring the sidebar hierarchy on https://astryx.atmeta.com/components.
 * Families with 2+ documented pages become collapsible groups in alphabetical order;
 * Utilities stays at the end of the component list, matching upstream.
 */
const componentGroups: ReadonlyArray<{
  id: string;
  label: string;
  labelZh: string;
  members: readonly string[];
  trailing?: boolean;
}> = [
  {
    id: "avatar",
    label: "Avatar",
    labelZh: "头像",
    members: ["Avatar", "AvatarGroup", "AvatarGroupOverflow", "AvatarStatusDot"],
  },
  {
    id: "bottom-sheet",
    label: "Bottom Sheet",
    labelZh: "底部抽屉",
    members: ["BottomSheet", "BottomSheetSwitcher"],
  },
  { id: "breadcrumbs", label: "Breadcrumbs", labelZh: "面包屑", members: ["Breadcrumbs", "BreadcrumbItem"] },
  {
    id: "button",
    label: "Button",
    labelZh: "按钮",
    members: ["Button", "ButtonGroup", "IconButton", "ToggleButton", "ToggleButtonGroup"],
  },
  { id: "card", label: "Card", labelZh: "卡片", members: ["Card", "ClickableCard", "SelectableCard", "SelectableCardGroup"] },
  {
    id: "chat",
    label: "Chat",
    labelZh: "对话",
    members: [
      "ChatComposer",
      "ChatComposerDrawer",
      "ChatComposerInput",
      "ChatComposerTokenElement",
      "ChatDictationButton",
      "ChatLayout",
      "ChatLayoutScrollButton",
      "ChatMessage",
      "ChatMessageBubble",
      "ChatMessageList",
      "ChatMessageMetadata",
      "ChatSendButton",
      "ChatSystemMessage",
      "ChatTokenizedText",
      "ChatToolCalls",
    ],
  },
  {
    id: "checkbox",
    label: "Checkbox",
    labelZh: "复选框",
    members: ["CheckboxInput", "CheckboxList", "CheckboxListItem"],
  },
  { id: "collapsible", label: "Collapsible", labelZh: "折叠面板", members: ["Collapsible", "CollapsibleGroup"] },
  {
    id: "command-palette",
    label: "Command Palette",
    labelZh: "命令面板",
    members: [
      "CommandPalette",
      "CommandPaletteEmpty",
      "CommandPaletteFooter",
      "CommandPaletteGroup",
      "CommandPaletteInput",
      "CommandPaletteItem",
      "CommandPaletteList",
    ],
  },
  { id: "context-menu", label: "Context Menu", labelZh: "右键菜单", members: ["ContextMenu", "ContextMenuItem"] },
  {
    id: "date-input",
    label: "Date Input",
    labelZh: "日期输入",
    members: ["DateInput", "DateRangeInput", "DateTimeInput"],
  },
  { id: "dialog", label: "Dialog", labelZh: "对话框", members: ["AlertDialog", "Dialog", "DialogHeader"] },
  { id: "drawer", label: "Drawer", labelZh: "抽屉", members: ["Drawer", "DrawerHeader"] },
  {
    id: "dropdown-menu",
    label: "Dropdown Menu",
    labelZh: "下拉菜单",
    members: [
      "DropdownMenu",
      "DropdownMenuCheckboxItem",
      "DropdownMenuDivider",
      "DropdownMenuGroup",
      "DropdownMenuItem",
      "DropdownMenuRadioGroup",
      "DropdownMenuRadioItem",
      "DropdownMenuSubMenu",
    ],
  },
  {
    id: "field",
    label: "Field",
    labelZh: "表单字段",
    members: ["Field", "FieldLabel", "FieldStatus", "InputClearButton", "InputGroup", "InputGroupText"],
  },
  {
    id: "indicator",
    label: "Indicator",
    labelZh: "指示器",
    members: ["CheckIndicator", "CheckboxIndicator", "RadioIndicator"],
  },
  {
    id: "layout",
    label: "Layout",
    labelZh: "布局",
    members: [
      "Center",
      "FormLayout",
      "Grid",
      "GridSpan",
      "HStack",
      "Layout",
      "LayoutContent",
      "LayoutFooter",
      "LayoutHeader",
      "LayoutPanel",
      "Section",
      "Stack",
      "StackItem",
      "VStack",
    ],
  },
  { id: "list", label: "List", labelZh: "列表", members: ["List", "ListItem"] },
  {
    id: "metadata-list",
    label: "Metadata List",
    labelZh: "元数据列表",
    members: ["MetadataList", "MetadataListItem"],
  },
  {
    id: "navigation",
    label: "Navigation",
    labelZh: "导航",
    members: [
      "MobileNav",
      "MobileNavToggle",
      "NavHeadingMenu",
      "NavHeadingMenuItem",
      "NavIcon",
      "SideNav",
      "SideNavCollapseButton",
      "SideNavHeading",
      "SideNavItem",
      "SideNavSection",
      "TopNav",
      "TopNavHeading",
      "TopNavItem",
      "TopNavMegaMenu",
      "TopNavMegaMenuFeaturedCard",
      "TopNavMegaMenuItem",
      "TopNavMenu",
    ],
  },
  { id: "radio", label: "Radio", labelZh: "单选", members: ["RadioList", "RadioListItem"] },
  {
    id: "segmented-control",
    label: "Segmented Control",
    labelZh: "分段控制",
    members: ["SegmentedControl", "SegmentedControlItem"],
  },
  {
    id: "markdown",
    label: "Markdown",
    labelZh: "Markdown",
    members: ["Markdown", "MarkdownPluginNodeRenderer"],
  },
  {
    id: "power-search",
    label: "Power Search",
    labelZh: "高级搜索",
    members: ["PowerSearch", "PowerSearchFilterEditor", "PowerSearchToken"],
  },
  {
    id: "selector",
    label: "Selector",
    labelZh: "选择器",
    members: ["ComplexSelector", "MultiSelector", "Selector", "SelectorOption", "TransferList", "TransferListSelector"],
  },
  { id: "stepper", label: "Stepper", labelZh: "步骤条", members: ["Step", "Stepper"] },
  {
    id: "table",
    label: "Table",
    labelZh: "表格",
    members: [
      "Table",
      "TableBody",
      "TableCell",
      "TableFooter",
      "TableHeader",
      "TableHeaderCell",
      "TableRow",
      "TableSelectionToolbar",
    ],
  },
  { id: "tabs", label: "Tabs", labelZh: "标签页", members: ["Tab", "TabList", "TabMenu"] },
  {
    id: "typeahead",
    label: "Typeahead",
    labelZh: "自动补全",
    members: ["BaseTypeahead", "Typeahead", "TypeaheadItem"],
  },
  {
    id: "utilities",
    label: "Utilities",
    labelZh: "工具组件",
    members: [
      "InternationalizationProvider",
      "LayerDepthProvider",
      "LayerProvider",
      "LinkProvider",
      "MediaTheme",
      "SyntaxTheme",
      "Theme",
      "createAnimator",
      "createDragToSnapPoints",
      "createPanGesture",
      "createReorderable",
      "createSwipe",
      "SnapPaging",
    ],
    trailing: true,
  },
];

function buildComponentTree(all: readonly ComponentDoc[]): ComponentNavNode[] {
  const byId = new Map(all.map((entry) => [entry.id, entry]));
  const grouped = new Set<string>();
  const regular: ComponentNavNode[] = [];
  const trailing: ComponentNavNode[] = [];

  for (const spec of componentGroups) {
    const entries: ComponentDoc[] = [];
    for (const memberId of spec.members) {
      const entry = byId.get(memberId);
      if (!entry) continue;
      grouped.add(memberId);
      entries.push(entry);
    }
    if (entries.length === 0) continue;
    const node: ComponentNavNode =
      entries.length === 1 && !spec.trailing
        ? { kind: "item", entry: entries[0] }
        : {
            kind: "group",
            id: spec.id,
            label: spec.label,
            labelZh: spec.labelZh,
            entries,
            trailing: spec.trailing,
          };
    (spec.trailing ? trailing : regular).push(node);
  }

  for (const entry of all) {
    if (!grouped.has(entry.id)) {
      regular.push({ kind: "item", entry });
    }
  }

  const sortKey = (node: ComponentNavNode) =>
    (node.kind === "group" ? node.label : node.entry.id).toLowerCase();
  regular.sort((a, b) => sortKey(a).localeCompare(sortKey(b)));
  return [...regular, ...trailing];
}

export const componentTree = buildComponentTree(components);

export const guideNavEntries = [guides.home, guides.theme, guides.playground] as const;

const groupByComponentId = new Map<string, ComponentGroupInfo>();
for (const node of componentTree) {
  if (node.kind === "group") {
    for (const entry of node.entries) {
      groupByComponentId.set(entry.id, { id: node.id, label: node.label, labelZh: node.labelZh });
    }
  }
}

export function getComponentGroup(id: string): ComponentGroupInfo | undefined {
  return groupByComponentId.get(id);
}

const orderedPages: Page[] = [
  ...guideNavEntries,
  guides.overview,
  ...componentTree.flatMap((node) => (node.kind === "item" ? [node.entry] : node.entries)),
];

export function getPrevNext(page: Page): { prev?: Page; next?: Page } {
  const index = orderedPages.findIndex((entry) => entry.id === page.id);
  if (index === -1) return {};
  return {
    prev: index > 0 ? orderedPages[index - 1] : undefined,
    next: index < orderedPages.length - 1 ? orderedPages[index + 1] : undefined,
  };
}
