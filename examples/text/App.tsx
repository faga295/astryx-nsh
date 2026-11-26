import { mount, signal, View } from "nsh";
import { Button, Text } from "astryx-nsh";

function App() {
  const expanded = signal(false);
  const boldTotal = signal(false);
  return (
    <View class="flex-1 gap-3 p-6">
      <Text content="Workspace activity" type="display-3" />
      <Text content="Session summary" type="supporting" />
      <Button
        label={expanded() ? "Show fewer lines" : "Show all lines"}
        onClick={() => expanded.set(!expanded())}
      />
      <View class="w-[240px] max-w-full">
        <Text
          testID="summary"
          content="The agent reviewed the workspace, updated three files, and ran the checks. 它已完成检查。"
          maxLines={expanded() ? 0 : 1}
        />
      </View>
      <Button label="Toggle bold total" onClick={() => boldTotal.set(!boldTotal())} />
      <Text
        content="12 / 24"
        type="code"
        weight={boldTotal() ? "bold" : "normal"}
        hasTabularNumbers
      />
    </View>
  );
}

mount(App);
