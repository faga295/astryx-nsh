import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, pixel, useTableRowExpansion } from "astryx-nsh/Table";

const projects = [
  { id: "design", name: "Design", owner: "Ada" },
  { id: "docs", name: "Docs", owner: "Lin" },
  { id: "archive", name: "Archive", owner: "Bea" },
];

function App() {
  const rows = signal(projects);
  const expanded = signal(new Set(["archive"]));
  const rowClicks = signal(false);
  const canOpenDocs = signal(true);
  const actions = signal(0);
  const spacious = signal(false);
  const detail = useTableRowExpansion<typeof projects[number]>({
    get expandedKeys() { return expanded(); },
    getRowKey: row => row.id,
    getRowLabel: row => row.id === "docs" ? " " : row.name,
    getIsItemExpandable: row => row.id !== "archive" && (row.id !== "docs" || canOpenDocs()),
    get panelVariant() { return spacious() ? "muted" : "transparent"; },
    get hasRowClickExpansion() { return rowClicks(); },
    renderExpanded: row => <Text>{"Owner: " + row.owner}</Text>,
    onToggle: id => {
      const next = new Set(expanded());
      if (next.has(id)) next.delete(id);
      else next.add(id);
      expanded.set(next);
    },
  });
  return <View>
    <Table label="Projects" density={spacious() ? "spacious" : "balanced"} isStriped dividers="rows" data={rows()} idKey="id" plugins={{ detail }}
      columns={[{ key: "name", header: "Project", width: pixel(155) },
        { key: "action", header: "Action", width: pixel(160),
          renderCell: row => <Button label={"Review " + row.name} onClick={() => actions.set(actions() + 1)} /> }]} />
    <Text>{"Reviews: " + actions()}</Text>
    <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 4 }}>
      <Button label="Toggle row clicks" onClick={() => rowClicks.set(!rowClicks())} />
      <Button label="Toggle Docs access" onClick={() => canOpenDocs.set(!canOpenDocs())} />
      <Button label="Toggle spacious style" onClick={() => spacious.set(!spacious())} />
      <Button label="Refresh projects" onClick={() => rows.set([projects[1], { ...projects[0], owner: "Kim" }, projects[2]])} />
      <Button label="Collapse all" onClick={() => expanded.set(new Set())} />
    </View>
  </View>;
}

mount(App);
