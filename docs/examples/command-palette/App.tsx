import { mount, signal, Text, View } from "nsh";
import { CommandPalette, createStaticSource } from "astryx-nsh";

const commands = ["Open", "Save"].map(label => ({ id: label, label }));
const source = createStaticSource(commands);

function App() {
  const last = signal("");
  return <View><CommandPalette isInline isOpen searchSource={source} onValueChange={id => last.set(id)} /><Text>{last() ? "Ran " + last() : ""}</Text></View>;
}
mount(App);
