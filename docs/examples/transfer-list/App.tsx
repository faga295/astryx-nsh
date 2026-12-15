import { mount, signal, View } from "nsh";
import { Text, TransferList, type TransferListOption } from "astryx-nsh";

const options: TransferListOption[] = [
  { value: "name", label: "Name", group: "Core" },
  { value: "status", label: "Status", group: "Core" },
  { value: "owner", label: "Owner", description: "Assigned owner", group: "People" },
  { value: "team", label: "Team", description: "Owning team", group: "People" },
  { value: "priority", label: "Priority", group: "Core" },
];

function App() {
  const value = signal<string[]>(["name", "status"]);

  return (
    <View class="p-6">
      <View style={{ width: "100%", maxWidth: 720 }}>
        <TransferList
          label="Visible columns"
          description="Move columns between available and selected, and reorder selected rows."
          options={options}
          value={value()}
          onChange={(next) => value.set(next)}
          selectedLabel="Visible columns"
          availableLabel="Available columns"
          hasSearch
          hasSelectAll
          hasClear
          reorderable={{
            onReorder: ({ key, to }) => {
              const next = value().filter((item) => item !== key);
              next.splice(to, 0, key);
              value.set(next);
            },
            isReorderable: (key) => key !== "name",
          }}
        />
        <View class="mt-3">
          <Text>{value().join(", ")}</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
