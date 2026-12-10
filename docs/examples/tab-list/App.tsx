import { mount, signal, View } from "nsh";
import { Tab, TabList } from "astryx-nsh";

function App() {
  const value = signal("home");
  return (
    <View class="p-6">
      <TabList value={value()} onChange={(next) => value.set(next)}>
        <Tab value="home" label="Home" />
        <Tab value="projects" label="Projects" />
        <Tab value="settings" label="Settings" />
      </TabList>
    </View>
  );
}

mount(App);
