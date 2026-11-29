import { mount, signal, Text as NativeText, View } from "nsh";
import { Button, Text } from "astryx-nsh";

function App() {
  const expanded = signal(false);
  const boldTotal = signal(false);
  return (
    <View class="flex-1 gap-3 p-6">
      <Text as="h2" type="display-3">Workspace activity</Text>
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
      <View class="w-[240px]">
        <Text testID="inline">Inline</Text>
        <Text testID="block" display="block">Block</Text>
        <Text testID="rich" type="supporting">
          <NativeText>
            {"Nested "}
            <NativeText testID="rich-emphasis" class="font-bold">emphasis</NativeText>
          </NativeText>
        </Text>
        <Text testID="capsize" maxLines={2} hasCapsize hasTruncateTooltip={false}>
          {"First line\nSecond line\nThird line"}
        </Text>
        <Text testID="two-lines" maxLines={2} hasTruncateTooltip={false}>
          {"First line\nSecond line\nThird line"}
        </Text>
      </View>
    </View>
  );
}

mount(App);
