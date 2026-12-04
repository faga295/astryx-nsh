import { computed, mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, useTableFilterState, useTableFiltering, type TableColumn, type TableFilterVariant } from "astryx-nsh/Table";

const projects = [{project: "Design", status: "active"}, {project: "Docs", status: "archived"}];
const columns: TableColumn<typeof projects[number]>[] = [
  { key: "project", header: "Project", filter: "name" },
  { key: "status", header: "Status", filter: {field: "status", operator: "is"} },
];
const searchConfig = {name: "projects", fields: [
  {key: "name", label: "Project", operators: [{key: "contains", value: {type: "string"}}]},
  {key: "status", label: "Status", operators: [{key: "is", value: {type: "enum",
    values: [{value: "active", label: "Active"}, {value: "archived", label: "Archived"}]}}]},
]};

function App() {
  const state = useTableFilterState();
  const variant = signal<TableFilterVariant>("popover");
  const filter = useTableFiltering<typeof projects[number]>({
    get filters() { return state.filters; },
    get variant() { return variant(); },
    onFilterChange: state.onFilterChange, searchConfig,
  });
  const visible = computed(() => projects.filter(row =>
    row.project.toLowerCase().includes(String(state.filters.project ?? "").toLowerCase()) &&
    (state.filters.status == null || row.status === state.filters.status)));
  return <View class="gap-2 p-3">
    <View class="flex-row gap-2">
      <Button label="Popover" onClick={() => variant.set("popover")} />
      <Button label="Inline" onClick={() => variant.set("inline")} />
      <Button label="Compact" onClick={() => variant.set("inline-compact")} />
    </View>
    <Table label="Projects" columns={columns} data={visible()} idKey="project" plugins={{filter}} />
    <Text>{visible().length + " matching projects"}</Text>
    <Button label="Clear filters" onClick={state.clearAll} />
  </View>;
}
mount(App);
