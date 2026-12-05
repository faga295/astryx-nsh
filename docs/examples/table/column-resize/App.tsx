import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, pixel, proportional, useTableColumnResize, type TableColumn } from "astryx-nsh/Table";

const projects = [{ code: "01", name: "Design", owner: "Ada", notes: "Ready" }];

function App() {
  const columns: TableColumn<typeof projects[number]>[] = [
    { key: "code", header: "Code", resizable: false, width: pixel(64) },
    { key: "name", header: "Project", width: pixel(120) },
    { key: "owner", header: <Text>Owner</Text>, width: proportional(1, {minWidth: 80}) },
    { key: "notes", header: "Notes", width: proportional(1, {minWidth: 80}) },
  ];
  const widths = signal<Record<string, number>>({});
  const changes = signal(0);
  const bounded = signal(false);
  const resize = useTableColumnResize({
    columns, get columnWidths() { return widths(); },
    get maxWidth() { return bounded() ? 300 : undefined; },
    onColumnResizeEnd: updates => {
      changes.set(changes() + 1);
      widths.set({...widths(), ...updates});
    },
  });
  return <View style={{ width: 540 }}>
    <Table label="Projects" data={projects} idKey="code" columns={columns} plugins={{resize}} />
    <Text>{"Commits " + changes()}</Text>
    <Text>{"Widths " + JSON.stringify(widths())}</Text>
    <Button label="Restore widths" onClick={() => widths.set({ name: 150 })} />
    <Button label="Toggle upper limit" onClick={() => bounded.set(!bounded())} />
  </View>;
}
mount(App);
