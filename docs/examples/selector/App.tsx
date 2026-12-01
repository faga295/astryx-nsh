import { mount, signal, Text, View } from "nsh";
import { Selector } from "astryx-nsh";

function App() {
  const team = signal<string | null>(null);
  return (
    <View class="gap-3 p-6">
      <Selector
        label="Team"
        hasSearch
        hasClear
        placeholder="Choose a team"
        searchPlaceholder="Filter teams"
        options={[
          "Design",
          { type: "divider" },
          {
            type: "section",
            title: "Engineering",
            options: [
              { value: "web", label: "Web", description: "Browser experience" },
              { value: "mobile", label: "Mobile", disabled: true },
            ],
          },
        ]}
        value={team()}
        onChange={(value) => team.set(value)}
      />
      <Text>{`Selected: ${team() ?? "none"}`}</Text>
    </View>
  );
}
mount(App);
