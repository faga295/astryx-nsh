import { mount, signal, Text, View } from "nsh";
import { CheckboxInput, ScrollableArea } from "astryx-nsh";

function App() {
  const showHistory = signal(true);
  return (
    <View class="flex-1 gap-3 p-4">
      <CheckboxInput label="Show activity history" value={showHistory()}
        onChange={(checked) => showHistory.set(checked)} />
      <ScrollableArea label="Workspace activity" role="region" height={120} padding={2}>
        <Text class="h-8 shrink-0">Workspace opened</Text>
        {() => showHistory() ? (
          <>
            <Text class="h-8 shrink-0">Task created</Text>
            <Text class="h-8 shrink-0">Tests started</Text>
            <Text class="h-8 shrink-0">Tests passed</Text>
            <Text class="h-8 shrink-0">Changes reviewed</Text>
          </>
        ) : null}
      </ScrollableArea>
      <ScrollableArea label="Open files" axis="inline" maxWidth={256} height={48} padding={2}>
        <View class="flex-row gap-2">
          <Text class="w-32 shrink-0">src/main.rs</Text>
          <Text class="w-32 shrink-0">tests/app.rs</Text>
          <Text class="w-32 shrink-0">README.md</Text>
        </View>
      </ScrollableArea>
    </View>
  );
}

mount(App);
