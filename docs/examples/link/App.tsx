import { mount, signal, Text, View } from "nsh";
import { Link } from "astryx-nsh";

function App() {
  const status = signal("Ready");
  return (
    <View class="gap-3">
      <Link href="/guide" hasUnderline onClick={event => {
        event.preventDefault();
        status.set("Opened guide");
      }}>Guide</Link>
      <Link onClick={() => status.set("Details shown")}>Show details</Link>
      <Link href="https://example.com/" isExternalLink>Website</Link>
      <Link href="/archive" isDisabled>Archive</Link>
      <Text>{status()}</Text>
    </View>
  );
}
mount(App);
