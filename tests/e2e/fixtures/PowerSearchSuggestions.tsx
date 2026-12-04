import { mount, signal, Text, View } from "nsh";
import { Button, createPowerSearchConfig, resolveOperatorLabel } from "astryx-nsh";
import { PowerSearch, usePowerSearchConfig, type InferData, type PowerSearchFilter } from "astryx-nsh/PowerSearch";

const fields = [
  { key: "name", type: "string", label: "Name" },
  { key: "color", type: "enum", label: "Color", enumValues: [
    { value: "r1", label: "Red" }, { value: "r2", label: "Red" }, { value: "rr", label: "Red rose" },
  ] },
] as const;
const projects: InferData<typeof fields>[] = [
  { name: "First", color: "r1" }, { name: "Second", color: "r2" },
];
const { applyFilters } = createPowerSearchConfig(fields);

function App() {
  const { config } = usePowerSearchConfig(fields, "projects");
  config.contentSearchFieldKey = "name";
  config.fields[1].operators = config.fields[1].operators.slice(0, 1);
  const operator = resolveOperatorLabel(config.fields[0].operators[1], key => key);
  const filters = signal<PowerSearchFilter[]>([]);
  const presentation = signal<"bottom-sheet" | "popover">("bottom-sheet");
  return (
    <View>
      <PowerSearch config={config} label="Projects" placeholder="Filter projects"
        presentation={presentation()} filters={filters()} onChange={next => filters.set(next)} />
      <Text>{"Operator " + operator}</Text>
      <Text>{"Matches " + applyFilters(filters(), projects).map(project => project.name).join(",")}</Text>
      <Text>{"Saved " + JSON.stringify(filters().map(f => [f.field, f.operator, f.value.value]))}</Text>
      <Button label="Clear saved filters" onClick={() => filters.set([])} />
      <Button label="Use popover" onClick={() => presentation.set("popover")} />
    </View>
  );
}
mount(App);
