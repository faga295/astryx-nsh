import type { TablePlugin } from "./base-plugins";

/** The accessibility pattern a Table element exposes. */
export type TableAccessibilityMode = "default" | "grid" | "treeGrid";

/**
 * One accessibility mode for a Table: a plain object that Table accepts by
 * shape. `plugin` is the mode's runtime, called when Table mounts this mode.
 * Pass `tableAccessibilityGrid` to `accessibility`.
 */
export interface TableAccessibilityModule {
  readonly mode: "grid" | "treeGrid";
  readonly plugin: <T extends Record<string, unknown>>() => TablePlugin<T>;
}

/** What a plugin gives the Table's accessibility slot. */
export interface TablePluginAccessibility {
  /** The module in effect when the Table has no `accessibility` prop. */
  readonly defaultModule?: TableAccessibilityModule;
  /** Whether the plugin's rows allow more than one selected row. */
  readonly multiselectable?: boolean;
}

/** Development facts used to explain why an accessibility module stays inert. */
export interface TableAccessibilityAdmissionInput {
  readonly rowModel: string;
  readonly idKey: unknown;
  readonly isRowWindowed: boolean;
  readonly hasCallerRole: boolean;
}

const pluginNames = new WeakMap<object, string>();

/** Records a named plugin's name for the slot's development warning. */
export function nameTablePlugin(plugin: object, name: string): void {
  pluginNames.set(plugin, name);
}

/** Whether a value matches the `{ mode, plugin }` accessibility module shape. */
export function isTableAccessibilityModule(
  value: unknown,
): value is TableAccessibilityModule {
  if (value == null || typeof value !== "object") return false;
  const candidate = value as Partial<TableAccessibilityModule>;
  return (
    typeof candidate.plugin === "function" &&
    (candidate.mode === "grid" || candidate.mode === "treeGrid")
  );
}

/**
 * Resolve the module in effect: explicit prop module, `null` to opt out of
 * plugin defaults, first plugin default in plugin order, or `null`.
 */
export function resolveTableAccessibility<T extends Record<string, unknown>>(
  accessibility: unknown,
  plugins: ReadonlyArray<TablePlugin<T>>,
): TableAccessibilityModule | null {
  if (accessibility === null) return null;
  if (isTableAccessibilityModule(accessibility)) return accessibility;
  for (const plugin of plugins) {
    const module = plugin.accessibility?.defaultModule;
    if (isTableAccessibilityModule(module)) return module;
  }
  return null;
}

/** Development diagnostic for a malformed prop or conflicting plugin defaults. */
export function describeTableAccessibilitySource<
  T extends Record<string, unknown>,
>(
  accessibility: unknown,
  plugins: ReadonlyArray<TablePlugin<T>>,
): string {
  if (accessibility === null || isTableAccessibilityModule(accessibility)) {
    return "";
  }
  if (accessibility !== undefined) {
    return "accessibility is not a module: pass a {mode, plugin} module, or null. Table uses no module from it.";
  }
  let winner: { module: TableAccessibilityModule; plugin: object } | null = null;
  for (const plugin of plugins) {
    const module = plugin.accessibility?.defaultModule;
    if (!isTableAccessibilityModule(module)) continue;
    if (winner == null) {
      winner = { module, plugin };
    } else if (module.mode !== winner.module.mode) {
      const firstName = pluginNames.get(winner.plugin) ?? "?";
      const nextName = pluginNames.get(plugin) ?? "?";
      return `the plugins "${firstName}" and "${nextName}" give default accessibility modules of different modes (${winner.module.mode}, ${module.mode}). Table uses the first; pass accessibility to choose.`;
    }
  }
  return "";
}

/** Why an admitted module stays inert in data mode, for development diagnostics. */
export function describeTableAccessibilityInertness(
  module: TableAccessibilityModule,
  facts: TableAccessibilityAdmissionInput,
): string {
  if (module.mode === "treeGrid") {
    return "no plugin gives the tree facts a tree grid needs";
  }
  if (facts.hasCallerRole) {
    return "the Table has a caller role";
  }
  if (facts.rowModel !== "flat") {
    return `the "${facts.rowModel}" row model is not flat`;
  }
  if (facts.isRowWindowed) {
    return "row windowing is on";
  }
  return facts.idKey == null
    ? "the Table has no explicit idKey"
    : "a row has no unique valid key";
}

function useTableAccessibilityGrid<
  T extends Record<string, unknown>,
>(): TablePlugin<T> {
  return {
    rowModel: "flat",
    transformTable(props) {
      return {
        ...props,
        htmlProps: { ...props.htmlProps, role: "grid" },
      };
    },
    transformBodyRow(props, _item, _index, context) {
      if (context == null || context.kind !== "product") return props;
      return {
        ...props,
        htmlProps: { ...props.htmlProps, tabIndex: -1 },
      };
    },
  };
}

/**
 * The grid accessibility module. It makes a flat, unwindowed data table with
 * unique keys expose `role="grid"` with a single roving row Tab stop and arrow,
 * Home, End, PageUp, PageDown, and Escape key handling.
 *
 * @example
 * ```
 * <Table label="People" data={people} columns={columns} idKey="id" accessibility={tableAccessibilityGrid} />
 * ```
 */
export const tableAccessibilityGrid: TableAccessibilityModule = Object.freeze({
  mode: "grid",
  plugin: useTableAccessibilityGrid,
});
