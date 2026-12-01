import { mount, signal, Text, View } from "nsh";
import { AppShell, Button } from "astryx-nsh";

function App() {
  const page = signal("Overview");
  return (
    <AppShell variant="section" contentPadding={4}
      banner={<Text>Project workspace</Text>}
      topNav={<Text>Astryx Studio</Text>}
      sideNav={<View class="gap-2 p-2">
        <Button label="Overview" onClick={() => page.set("Overview")} />
        <Button label="Activity" onClick={() => page.set("Activity")} />
      </View>}>
      <Text>{page()}</Text>
    </AppShell>
  );
}
mount(App);
