import { mount, signal, Text, View } from "nsh";
import { Button } from "astryx-nsh";
import { Table, useTableColumnSettings, useTableRowStatus, useTableTreeData, useTableTreeState } from "astryx-nsh/Table";

type Folder = { id: number; name: string; folders?: Folder[] };
const leaf: Folder = { id: 4, name: "API" };
const docs: Folder = { id: 3, name: "Docs", folders: [leaf] };
const design: Folder = { id: 2, name: "Design" };
const root: Folder = { id: 1, name: "Projects", folders: [docs, design] };
const records = [root];

function App() {
  const expanded = signal<ReadonlySet<string>>(new Set(["1"]));
  const tree = useTableTreeState({
    data: records, idKey: item => item.id, childrenKey: "folders",
    get expandedIds() { return expanded(); },
    onExpandedIdsChange: next => expanded.set(next),
    sortSiblings: rows => rows.sort((a, b) => a.name < b.name ? -1 : a.name > b.name ? 1 : 0),
  });
  const reviewing = signal(false);
  const statuses = useTableRowStatus<Folder>({
    getStatus: row => {
      if (row === docs) return reviewing() ? { status: "warning", label: "In review" } : { status: "success", label: "Ready" };
      if (row === design) return { color: "#8726dd", label: "Draft" };
      return null;
    },
  });
  const treeData = useTableTreeData<Folder>({
    getRowMeta: tree.treeConfig.getRowMeta,
    onToggleItem: tree.treeConfig.onToggleItem,
    getRowLabel: folder => folder.name,
    get hasExpandableRows() { return tree.treeConfig.hasExpandableRows; },
    get isAllExpanded() { return tree.isAllExpanded; },
    onExpandAll: tree.expandAll,
    onCollapseAll: tree.collapseAll,
    treeColumnKey: "name",
    hasExpandAllControl: true,
    hasRowClickExpansion: true,
  });
  const keys = signal<readonly string[]>(["id", "name", "review"]);
  const settings = useTableColumnSettings({
    columns: [{ key: "id", label: "ID" }, { key: "name", label: "Folder" }, { key: "review", label: "Review" }],
    get activeColumnKeys() { return keys(); },
    onChangeActiveColumnKeys: next => keys.set(next),
  });
  return <View>
    <Button label={keys().includes("name") ? "Hide folder column" : "Show folder column"}
      onClick={() => keys.set(keys().includes("name") ? ["id", "review"] : ["id", "name", "review"])} />
    <Text>{tree.isAllExpanded === true ? "All folders expanded" :
      tree.isAllExpanded === "indeterminate" ? "Some folders expanded" : "All folders collapsed"}</Text>
    <Table label="Folders" idKey="id" data={tree.visibleData} plugins={{ settings, status: statuses, tree: treeData }}
      columns={[
        { key: "id", header: "ID" },
        { key: "name", header: "Folder", renderCell: item => <Text>{item.name}</Text> },
        { key: "review", header: "Review", renderCell: item => item === docs
          ? <Button label="Toggle review" onClick={() => reviewing.update(previous => !previous)} /> : null },
      ]} />
  </View>;
}
mount(App);
