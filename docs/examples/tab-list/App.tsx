import { mount, signal, View } from "nsh";
import { Tab, TabList } from "astryx-nsh";

function App() {
  const value = signal("tab-1");
  return (
    <View class="p-6">
      <TabList value={value()} onChange={(next) => value.set(next)}>
        <Tab value="tab-1" label="Overview" />
        <Tab value="tab-2" label="Activity" />
      </TabList>
    </View>
  );
}

mount(App);
