import { mount, signal, Text, View } from "nsh";
import { Icon, IconButton } from "astryx-nsh";

function App() {
  const copies = signal(0);
  return (
    <View class="flex-row items-center gap-3">
      <IconButton label="Copy" icon={<Icon icon="copy" size="sm" />} tooltip="Copy to clipboard"
        onClick={() => copies.update(n => n + 1)} />
      <IconButton label="Unavailable" icon={<Icon icon="close" size="sm" />} isDisabled />
      <Text>{`Copies: ${copies()}`}</Text>
    </View>
  );
}
mount(App);
