import { mount, signal, View } from "nsh";
import {
  PowerSearch,
  type PowerSearchConfig,
  type PowerSearchFilter,
} from "astryx-nsh";

const config: PowerSearchConfig = {
  name: "IssueSearch",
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

function App() {
  const filters = signal<PowerSearchFilter[]>([]);
  return (
    <View class="p-6">
      <PowerSearch
        config={config}
        filters={filters()}
        onChange={(next) => filters.set(next)}
      />
    </View>
  );
}

mount(App);
