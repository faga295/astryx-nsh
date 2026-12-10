import { mount, signal, View } from "nsh";
import {
  PowerSearch,
  type PowerSearchConfig,
  type PowerSearchFilter,
} from "astryx-nsh";

const config: PowerSearchConfig = {
  name: "BasicSearch",
  fields: [
    {
      key: "status",
      label: "Status",
      defaultOperator: "is",
      operators: [
        {
          key: "is",
          label: "is",
          value: {
            type: "enum",
            values: [
              { value: "open", label: "Open" },
              { value: "in_progress", label: "In Progress" },
              { value: "closed", label: "Closed" },
            ],
          },
        },
      ],
    },
    {
      key: "title",
      label: "Title",
      defaultOperator: "contains",
      operators: [
        { key: "contains", label: "contains", value: { type: "string" } },
      ],
    },
  ],
};

const initialFilters: PowerSearchFilter[] = [
  { field: "status", operator: "is", value: { type: "enum", value: "open" } },
  {
    field: "title",
    operator: "contains",
    value: { type: "string", value: "dashboard" },
  },
];

function App() {
  const filters = signal<PowerSearchFilter[]>(initialFilters);

  return (
    <View class="p-6">
      <View style={{ width: "100%", maxWidth: 400 }}>
        <PowerSearch
          config={config}
          filters={filters()}
          onChange={(next) => filters.set([...next])}
          placeholder="Search by status, title..."
        />
      </View>
    </View>
  );
}

mount(App);
