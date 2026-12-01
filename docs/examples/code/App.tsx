import { mount, Text, View } from "nsh";
import { Code } from "astryx-nsh";

function App() {
  return <View class="gap-2 p-6">
    <Code>cargo test</Code>
    <Text>Open <Code>src/lib.rs</Code> to see the exports.</Text>
    <Code size="inherit" color="secondary">Cargo.toml</Code>
  </View>;
}
mount(App);
