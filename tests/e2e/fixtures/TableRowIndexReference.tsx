import {mount, signal, View} from "nsh";
import {Button, Table as RootTable} from "astryx-nsh";
import {Table, useTableRowIndex, useTableRowsVirtualization} from "astryx-nsh/Table";

const alpha = Object.freeze({id: "Alpha", group: "shared"});
const beta = Object.freeze({id: "Beta", group: "shared"});
const rows = [alpha, beta];
const columns = [{key: "id", header: "Project"}];
const byId = (row: typeof rows[number]) => row.id;
const byGroup = (row: typeof rows[number]) => row.group;

function App() {
  const step = signal(0);
  const offset = signal(false);
  const fresh = [{...beta}, {...alpha}];
  const cases = [
    {data: rows},
    {data: [beta, alpha]},
    {data: fresh},
    {data: fresh, getRowKey: byId},
    {data: fresh, getRowKey: byGroup},
    {data: [], getRowKey: byGroup},
    {},
  ];
  const config = {
    get label() { return offset() ? "Rank" : "#"; },
    get startFrom() { return offset() ? 10 : 1; },
    get data() { return cases[step()].data; },
    get getRowKey() { return cases[step()].getRowKey; },
  };
  const index = useTableRowIndex(config);
  const standalone = useTableRowIndex(config);
  const windowIndex = useTableRowIndex({get startFrom() { return config.startFrom; }});
  const many = Array.from({length: 80}, (_, i) => ({id: "Entry " + i}));
  const viewport = useTableRowsVirtualization({rowHeight: 44, initialViewportHeight: 140});
  return <View>
    <Button label="Change reference" onClick={() => step.set((step() + 1) % cases.length)} />
    <Button label="Change numbering" onClick={() => offset.set(!offset())} />
    <RootTable label="Root reference" columns={columns} data={rows} plugins={{index}} idKey="id" />
    <Table label="Subpath reference" columns={columns} data={rows} plugins={{index}} idKey="id" />
    <Table label="Transformed reference" columns={standalone.transformColumns(columns)} data={rows} idKey="id" />
    <View style={{height: 140}}>
      <Table label="Window reference" columns={columns} data={many} idKey="id" plugins={{windowIndex}} virtualization={viewport} />
    </View>
  </View>;
}
mount(App);
