import { mount, signal, View } from "nsh";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const lineNumbers = signal(true);
  const wordWrap = signal(false);
  const minimap = signal(false);
  const autoSave = signal(true);

  const summary = () => {
    const enabled: string[] = [];
    if (lineNumbers()) enabled.push("Line numbers");
    if (wordWrap()) enabled.push("Word wrap");
    if (autoSave()) enabled.push("Auto-save");
    return enabled.length ? `Enabled: ${enabled.join(", ")}` : "Enabled: none";
  };

  return (
    <View class="p-6">
      <VStack gap={3}>
        <DropdownMenu button={{ label: "View options" }} menuWidth={240}>
          <DropdownMenuCheckboxItem
            label="Line numbers"
            description="Display gutter line counts"
            value={lineNumbers()}
            onChange={(next) => lineNumbers.set(next)}
          />
          <DropdownMenuCheckboxItem
            label="Word wrap"
            value={wordWrap()}
            onChange={(next) => wordWrap.set(next)}
          />
          <DropdownMenuCheckboxItem
            label="Minimap"
            value={minimap()}
            isDisabled
            onChange={(next) => minimap.set(next)}
          />
          <DropdownMenuCheckboxItem
            label="Auto-save (closes menu)"
            value={autoSave()}
            hasCloseOnSelect
            onChange={(next) => autoSave.set(next)}
          />
        </DropdownMenu>
        <Text type="supporting" color="secondary">
          {summary()}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
