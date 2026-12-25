import type { JSX, ViewRef } from "nsh";
import { tablePluginSlots, type TableContextActions, type TableProps } from "astryx-nsh/native";
import {
  nameTablePlugin,
  type TableAccessibilityMode,
  type TablePluginAccessibility,
} from "./accessibility";
import type { TableColumn } from "./column-widths";

type NativeDescriptor = Exclude<NonNullable<TableProps["plugins"]>[string], {transformColumns: unknown}>;
type RenderProps = {htmlProps: Record<string, unknown>; xstyle: unknown[]};
type RowProps = RenderProps & {children: JSX.Element; afterRow?: JSX.Element; ref?: ViewRef};
type CellProps<T extends Record<string, unknown>> = RenderProps & {
  contextMenuActions?: TableContextActions; columnIndex?: number; columns?: readonly TableColumn<T>[];
};

interface RenderContext {
  readonly mode: "data" | "children";
  readonly rowModel: "flat" | "tree" | "grouped" | "detail" | "custom";
  readonly accessibility?: TableAccessibilityMode;
  readonly logicalRowCount: number;
  readonly headerRowCount: number;
  readonly viewport: ViewRef;
}
interface RowContext {
  readonly key: string | number | undefined;
  readonly identityStatus: "valid" | "missing" | "invalid" | "duplicate";
  readonly kind: "product" | "synthetic" | "unknown";
  readonly logicalIndex: number;
  readonly logicalRowCount: number;
  readonly headerRowCount: number;
  readonly render: RenderContext;
}
interface TransformPlugin<T extends Record<string, unknown>> {
  readonly rowModel?: RenderContext["rowModel"];
  readonly accessibility?: TablePluginAccessibility;
  readonly renderState?: {
    subscribe(listener: () => void): () => void;
    getSnapshot(): Readonly<{isLoading: boolean; hasMore?: boolean}>;
    getServerSnapshot(): Readonly<{isLoading: boolean; hasMore?: boolean}>;
  };
  transformColumns?(columns: TableColumn<T>[]): TableColumn<T>[];
  transformTable?(props: RenderProps): RenderProps;
  transformHeaderRow?(props: RowProps): RowProps;
  transformHeaderCell?(props: HeaderCellProps<T>, column: TableColumn<T>, index: number, columns: readonly TableColumn<T>[]): HeaderCellProps<T>;
  transformBodyRow?(props: RowProps, item: T, index: number, context?: RowContext): RowProps;
  transformBodyCell?(props: BodyCellProps<T>, column: TableColumn<T>, item: T, index: number, columns: readonly TableColumn<T>[], context?: RowContext): BodyCellProps<T>;
  transformScrollWrapper?(props: ScrollProps, context?: RenderContext): ScrollProps;
  transformTableContext?(children: JSX.Element): JSX.Element;
}
type HeaderCellProps<T extends Record<string, unknown>> = CellProps<T> & {
  before?: JSX.Element; content?: JSX.Element; after?: JSX.Element; overlay?: JSX.Element; below?: JSX.Element;
};
type BodyCellProps<T extends Record<string, unknown>> = CellProps<T> & {isContentSuppressed?: boolean};
type ScrollProps = RenderProps & {beforeTable?: JSX.Element; afterTable?: JSX.Element};

export type TablePlugin<T extends Record<string, unknown> = Record<string, unknown>> = TransformPlugin<T> | (NativeDescriptor & TransformPlugin<T>);
export type InstalledTablePlugin<T extends Record<string, unknown>> = NativeDescriptor | Required<Pick<TransformPlugin<T>, "transformColumns">>;

const slots = new Map(tablePluginSlots().map((name, index) => [name, index]));
interface Sequence {
  next: WeakMap<object, Sequence>;
  plugins?: object[];
}
const sequences: Sequence = {next: new WeakMap()};
const methods = new Set(["transformColumns", "transformTable", "transformHeaderRow", "transformHeaderCell",
  "transformBodyRow", "transformBodyCell", "transformScrollWrapper", "transformTableContext"]);
const descriptors = ["stickyColumns", "activeColumnKeys", "rowIndex", "sortable", "pagination", "selectionHeader",
  "rowStatus", "columnResize", "bindDetailRow", "loadCommand", "onToggleGroup", "bindTreeData"];
declare const process: {env?: {NODE_ENV?: string}} | undefined;

const validated = new WeakMap<object, Set<string>>();
function validate(name: string, plugin: object) {
  const names = validated.get(plugin);
  if (names?.has(name)) return;
  if (names) names.add(name);
  else validated.set(plugin, new Set([name]));
  if (descriptors.some(key => key in plugin)) return;
  let active = false;
  for (const key of Object.keys(plugin)) {
    if (key === "renderState" || key === "accessibility") {
      active ||= Reflect.get(plugin, key) != null;
    } else if (methods.has(key)) {
      const value: unknown = Reflect.get(plugin, key);
      if (typeof value === "function") active = true;
      else if (value != null) console.warn('Table: Plugin "' + name + '" has non-function value for "' + key + '".');
    } else if (key !== "rowModel") {
      console.warn('Table: Plugin "' + name + '" has unknown key "' + key + '".');
    }
  }
  if (!active) console.warn('Table: Plugin "' + name + '" has no transform methods.');
}

/** Prepend the base plugins and reuse the array for the same ordered plugin instances. */
export function useBaseTablePlugins<T extends Record<string, unknown> = Record<string, unknown>>(
  basePlugins: readonly TablePlugin<T>[], userPlugins?: Record<string, TablePlugin<T>>,
): TablePlugin<T>[] {
  return orderedPlugins(basePlugins, userPlugins);
}

export function orderedPlugins<P extends object>(basePlugins: readonly P[], userPlugins?: Record<string, P>): P[] {
  const entries = Object.entries(userPlugins ?? {}).sort(([a], [b]) =>
    (slots.get(a) ?? slots.size) - (slots.get(b) ?? slots.size));
  const merged = [...basePlugins, ...entries.map(([, plugin]) => plugin)];
  let node = sequences;
  for (const plugin of merged) {
    let next = node.next.get(plugin);
    if (!next) {
      next = {next: new WeakMap()};
      node.next.set(plugin, next);
    }
    node = next;
  }
  node.plugins ??= merged;
  if (typeof process === "undefined" || process.env?.NODE_ENV !== "production") {
    for (const [name, plugin] of entries) {
      nameTablePlugin(plugin, name);
      validate(name, plugin);
    }
  }
  return node.plugins as P[];
}
