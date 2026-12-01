import { mount, View } from "nsh";
import { Spinner } from "astryx-nsh";

function App() {
  return (
    <View class="flex-row items-center gap-3">
      <Spinner size="sm" />
      <Spinner label="Syncing files" />
      <Spinner size="lg" shade="subtle" accessibilityLabel="Searching" />
      <View class="bg-black rounded-lg p-2">
        <Spinner size="xl" shade="onMedia" accessibilityLabel="Uploading" />
      </View>
    </View>
  );
}
mount(App);
