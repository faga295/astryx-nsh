import { mount, signal, View } from "nsh";
import { Button, Table as RootTable, useTableRowIndex, type TableColumn } from "astryx-nsh";
import { Table } from "astryx-nsh/Table";

const marker = Symbol("column metadata");
const record = {id: "Design"};
function columnSet(label: string) {
  const columns = [Object.freeze({key: "id", header: label, [marker]: label})];
  Object.freeze(columns);
  return columns;
}
const initial = columnSet("Original");
const replaced = columnSet("Replacement");
const empty: TableColumn[] = [];
Object.freeze(empty);

function App() {
  const phase = signal(0);
  const columns = () => [initial, replaced, replaced, empty, undefined][phase()];
  const index = useTableRowIndex();

  function pipeline() {
    let previous: TableColumn[] = [];
    const inspect = {transformColumns(input: TableColumn[]) {
      const source = columns();
      let header: string;
      if (source === undefined) {
        if (input.length !== 1 || input[0].key !== "id") throw Error("missing generated column");
        header = "Generated";
      } else if (source === empty) {
        if (input !== empty || input.length) throw Error("lost explicit empty array");
        header = "Empty";
      } else {
        const indexed = phase() === 2;
        const original = input[indexed ? 1 : 0];
        if (indexed ? input === source || input.length !== 2 : input !== source) throw Error("wrong array");
        if (original !== source[0] || !(marker in original)) throw Error("lost column or metadata");
        header = (indexed ? "Indexed " : "") + String(original[marker]);
      }
      previous = [{key: "id", header}];
      return previous;
    }};
    const confirm = {transformColumns(input: TableColumn[]) {
      if (input !== previous) throw Error("lost transform result");
      return input;
    }};
    return (): Record<string, typeof index | typeof inspect> => phase() === 2 ? {index, inspect, confirm} : {inspect, confirm};
  }

  const liveHeader = signal("Initial header");
  const liveColumns = [{key: "id", get header() { return liveHeader(); }}];
  const live = {transformColumns(input: TableColumn[]) {
    if (input !== liveColumns) throw Error("lost reactive column source");
    return input;
  }};
  const root = pipeline();
  const subpath = pipeline();
  return <View>
    <RootTable label="Root columns" data={[record]} columns={columns()} plugins={root()} />
    <Table label="Subpath columns" data={[record]} columns={columns()} plugins={subpath()} />
    <Table label="Reactive columns" data={[record]} columns={liveColumns} plugins={{live}} />
    <Button label="Change header" onClick={() => liveHeader.set("Updated header")} />
    <Button label="Next columns" onClick={() => phase.set((phase() + 1) % 5)} />
  </View>;
}
mount(App);
