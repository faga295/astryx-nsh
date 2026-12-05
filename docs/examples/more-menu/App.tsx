import { mount, signal, Text, View } from "nsh";
import { MoreMenu } from "astryx-nsh";

function App() {
  const result = signal("No action selected");
  return <View class="items-start gap-2 p-6">
    <MoreMenu label="File actions" items={[
      { label: "Rename", onClick: () => result.set("Rename") },
      { label: "Duplicate", onClick: () => result.set("Duplicate") },
    ]} />
    <Text>{result()}</Text>
  </View>;
}
mount(App);
