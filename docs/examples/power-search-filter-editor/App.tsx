import { mount, signal, View } from "nsh";
import {
  PowerSearchFilterEditor,
  Text,
  type PowerSearchConfig,
  type PowerSearchFilter,
} from "astryx-nsh";

const config: PowerSearchConfig = {
  name: "FilterEditorDemo",
  fields: [
    {
      key: "status",
      label: "Status",
      defaultOperator: "is",
      operators: [
        {
          key: "is",
          label: "is",
          value: { type: "string" },
        },
        { key: "contains", label: "contains", value: { type: "string" } },
      ],
    },
  ],
};

const initialFilter: PowerSearchFilter = {
  field: "status",
  operator: "is",
  value: { type: "string", value: "open" },
};

function App() {
  const filter = signal<PowerSearchFilter | null>(initialFilter);
  const status = signal("Ready");

  return (
    <View class="p-6">
      <View style={{ width: "100%", maxWidth: 420 }}>
        <PowerSearchFilterEditor
          config={config}
          filter={filter() ?? initialFilter}
          mode={filter() ? "edit" : "create"}
          onSave={(next) => {
            filter.set(next);
            status.set(next ? "Saved" : "Deleted");
          }}
          onCancel={() => status.set("Cancelled")}
          saveButtonLabel="Save"
        />
        <View class="mt-3">
          <Text>{status()}</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
