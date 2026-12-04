import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { pixel, Table, useTableGroupedRows } from "astryx-nsh/Table";

const initial = [
  { name: "Ada", team: "Core", count: 5, groupKey: "user data" },
  { name: "Lin", team: "Infra", count: 2, groupKey: "user data" },
  { name: "Kai", team: "Core", count: 3, groupKey: "user data" },
];

function App() {
  const people = signal(initial);
  const collapsed = signal(new Set<string>());
  const custom = signal(false);
  const grouped = useTableGroupedRows({
    get data() { return people(); },
    groupBy: person => person.team,
    groupOrder: ["Infra"],
    get collapsedGroups() { return collapsed(); },
    onToggleGroup(key) {
      const next = new Set(collapsed());
      if (next.has(key)) next.delete(key);
      else next.add(key);
      collapsed.set(next);
    },
    getRowKey: person => person.name,
    get renderGroupHeader() {
      return custom() ? (key: string, count: number, closed: boolean) =>
        <Text>{key + " · " + count + (closed ? " closed" : " open")}</Text> : undefined;
    },
  });
  return <View style={{ width: 360 }}>
    <Button label="Add member" onClick={() => people.set([...initial, { ...initial[0], name: "Bea" }])} />
    <Button label="Change headings" onClick={() => custom.set(!custom())} />
    <Button label="Clear data" onClick={() => people.set([])} />
    <Table label="Teams" data={grouped.data} idKey={grouped.idKey} plugins={{ grouped: grouped.plugin }}
      columns={[
        { key: "name", header: "Member", width: pixel(260), renderCell: person => {
          if (!person.name) throw new Error("Group header reached the member renderer");
          return <Text>{person.name}</Text>;
        } },
        { key: "team", header: "Team", width: pixel(300) },
        { key: "count", header: "Count", width: pixel(200) },
      ]} />
  </View>;
}

mount(App);
