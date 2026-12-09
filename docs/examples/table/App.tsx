import { mount, View } from "nsh";
import { Table, type TableColumn } from "astryx-nsh";

const columns: TableColumn[] = [
  { key: "name", header: "Name" },
  { key: "role", header: "Role" },
  { key: "status", header: "Status" },
];

const data = [
  { name: "Alice Chen", role: "Engineer", status: "Active" },
  { name: "Bob Smith", role: "Designer", status: "Active" },
  { name: "Carol Wu", role: "PM", status: "Away" },
];

function App() {
  return (
    <View class="p-6">
      <Table columns={columns} data={data} />
    </View>
  );
}

mount(App);
