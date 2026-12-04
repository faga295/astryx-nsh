import { computed, mount, signal, Text, View } from "nsh";
import { Button, type PowerSearchOperatorValue } from "astryx-nsh";
import { Table, useTableFiltering, useTableFilterState } from "astryx-nsh/Table";

const operators: PowerSearchOperatorValue[] = [
  { type: "float", minValue: -5, maxValue: 10 }, { type: "integer" },
  { type: "enum_list", values: [{value: "design", label: "Design"}, {value: "docs", label: "Docs"}] },
  { type: "string_list" }, { type: "entity_list", searchSource: {
    bootstrap: () => [], search: () => [{id: "42", label: "Ada"}],
  } },
  { type: "date_absolute" }, { type: "time" }, { type: "nested" },
];
const columns = [{ key: "value", header: "Value", filter: "field" }, { key: "other", header: "Other" }];
const rows = [{value: "A", other: "B"}];
function App() {
  const selected = signal(0);
  const compact = signal(false);
  const state = useTableFilterState({value: 2});
  const configuration = computed(() => ({name: "test", fields: [{
    key: "field", label: "Field", defaultOperator: operators[selected()].type,
    operators: operators.map(value => ({key: value.type, value})),
  }]}));
  const plugin = useTableFiltering({
    get variant() { return compact() ? "inline-compact" : "inline"; },
    get filters() { return state.filters; },
    get searchConfig() { return configuration(); }, onFilterChange: state.onFilterChange,
  });
  return <View class="gap-1">
    <Button label="Next operator" onClick={() => {
      state.clearAll();
      selected.update(i => (i + 1) % operators.length);
    }} />
    <Button label="Toggle compact" onClick={() => compact.update(v => !v)} />
    <Text>{operators[selected()].type}</Text>
    <Table label="Filter operators" columns={columns} data={rows} plugins={{filter: plugin}} />
    <Text>{"Value = " + JSON.stringify(state.filters.value ?? null)}</Text>
  </View>;
}
mount(App);
