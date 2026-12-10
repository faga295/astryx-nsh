import { mount, signal, View } from "nsh";
import { MultiSelector } from "astryx-nsh";

function App() {
  const value = signal<string[]>([]);
  return (
    <View class="p-6">
      <MultiSelector
        width={300}
        label="Columns"
        options={["Name", "Email", "Role", "Status", "Created"]}
        value={value()}
        onChange={(next) => value.set(next)}
        placeholder="Select columns..."
      />
    </View>
  );
}

mount(App);
