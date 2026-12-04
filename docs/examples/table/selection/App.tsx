import { computed, mount, signal, Text, View } from "nsh";
import { Button, toSearchFilters } from "astryx-nsh";
import {
  Table, TableSelectionToolbar, useTableFilterState, useTableSelection, useTableSelectionState,
  useTableStickyColumns, useTableColumnSettings, useTableColumnSettingsState, type UseTableSelectionStateConfig,
} from "astryx-nsh/Table";

const projects = [
  { id: "design", enabled: true, selectable: true },
  { id: "docs", enabled: true, selectable: true },
  { id: "archived", enabled: false, selectable: true },
  { id: "private", enabled: true, selectable: false },
];

function App() {
  const keys = signal(new Set(["archived", "other-page"]));
  const filters = useTableFilterState();
  const secondPage = signal(false);
  const highlight = signal(true);
  const columns = [{ key: "id", header: "Project", filter: "id" }, { key: "enabled", header: "Enabled" }];
  const activeColumns = signal<readonly string[]>(["id"]);
  const settings = useTableColumnSettingsState({
    columns: [{ key: "id", label: "Project", isAlwaysVisible: true }, { key: "enabled", label: "Enabled" }],
    get activeColumnKeys() { return activeColumns(); },
    onChangeActiveColumnKeys: keys => activeColumns.set(keys),
    defaultColumnKeys: ["id"],
  });
  const searchConfig = { name: "projects", fields: [{ key: "id", label: "Project",
    operators: [{ key: "equals", value: { type: "string" } }] }] };
  const visible = computed(() => {
    const page = secondPage() ? [{ id: "other-page", enabled: true, selectable: true }] : projects;
    const [filter] = toSearchFilters(filters.filters, columns, searchConfig);
    return filter ? page.filter(project => project.id === filter.value.value) : page;
  });
  const setSelectedKeys: UseTableSelectionStateConfig<typeof projects[number]>["setSelectedKeys"] =
    update => keys.update(previous => typeof update === "function" ? update(previous) : update);
  const selection = useTableSelectionState({
    get data() { return visible(); },
    idKey: "id",
    getIsItemSelectable: project => project.selectable,
    getIsItemEnabled: project => project.enabled,
    get selectedKeys() { return keys(); },
    setSelectedKeys,
  });
  const { selectionConfig } = selection;
  const plugin = useTableSelection({
    ...selectionConfig,
    getRowLabel: project => project.id,
    get hasRowHighlight() { return highlight(); },
  });
  const columnSettings = useTableColumnSettings(settings.columnSettingsConfig);
  const sticky = useTableStickyColumns({ startKeys: ["id"] });
  return <View>
    <Text>{selectionConfig.getIsAllSelected() ? "All visible projects selected" :
      selectionConfig.getIsIndeterminate?.() ? "Some visible projects selected" : "No visible projects selected"}</Text>
    <Table label="Projects" columns={columns}
      data={visible()} idKey="id" plugins={{ selection: plugin, sticky, columnSettings }} />
    <Button label="Toggle empty filter" onClick={() => filters.filters.id == null
      ? filters.onFilterChange("id", "unlisted") : filters.clearAll()} />
    <Button label="Change page" onClick={() => secondPage.update(value => !value)} />
    <Button label="Toggle selection highlight" onClick={() => highlight.update(value => !value)} />
    <Button label="Show Enabled first" onClick={() => settings.setActiveColumnKeys(["enabled"])} />
    <Button label="Reset columns" onClick={settings.resetToDefault} />
    <Text>{"Selected keys: " + [...selection.selectionState.selectedKeys].sort().join(", ")}</Text>
    <TableSelectionToolbar selection={selection.selectionState} />
  </View>;
}
mount(App);
