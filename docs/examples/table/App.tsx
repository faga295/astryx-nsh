import { mount, signal, View } from "nsh";
import {
  Table, paginateData, useTablePagination, useTableColumnsVirtualization, useTableSortable, useTableStickyColumns,
  type TableColumn, type TableSortState,
} from "astryx-nsh";

const weeks = Array.from({ length: 26 }, (_, index) => index + 1);
const columns: TableColumn[] = [
  { key: "project", header: "Project", sortable: true, width: { type: "pixel", value: 100 } },
  ...weeks.map(week => ({
    key: "w" + week, header: "Week " + week,
    width: { type: "pixel" as const, value: 88 },
  })),
];
const projects = ["Design", "Docs", "Research", "Support"].map((project, index) => ({
  id: project, project,
  ...Object.fromEntries(weeks.map(week => ["w" + week, week * (index + 1)])),
}));

function App() {
  const page = signal(1);
  const sort = signal<TableSortState<"project">>([]);
  const sortedProjects = () => {
    const direction = sort()[0]?.direction;
    return direction === "descending" ? [...projects].reverse() : projects;
  };
  const virtualization = useTableColumnsVirtualization({ initialViewportWidth: 340 });
  const sticky = useTableStickyColumns({ startKeys: ["project"] });
  return <View style={{ width: 340, height: 190 }}>
    <Table label="Projects" columns={columns} data={paginateData(sortedProjects(), page(), 2)} idKey="id"
      virtualization={virtualization} plugins={{ sticky, pagination: useTablePagination({ page: page(), onPageChange: next => page.set(next), totalItems: projects.length, pageSize: 2 }), sort: useTableSortable({ sort: sort(), onSortChange: next => sort.set(next) }) }} isStriped />
  </View>;
}
mount(App);
