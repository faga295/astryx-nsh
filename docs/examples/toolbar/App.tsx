import { mount, signal, View } from "nsh";
import { Button, Selector, Tab, TabList, Toolbar } from "astryx-nsh";

function App() {
  const tab = signal("overview");
  const status = signal<string | null>(null);
  return (
    <View class="p-6">
      <Toolbar
        label="Table actions"
        size="sm"
        dividers={["bottom"]}
        startContent={
          <TabList value={tab()} onChange={(next) => tab.set(next)}>
            <Tab label="Overview" value="overview" />
            <Tab label="Activity" value="activity" />
          </TabList>
        }
        endContent={
          <>
            <Selector
              label="Status"
              isLabelHidden
              placeholder="Status"
              size="sm"
              options={["Open", "In progress", "Done"]}
              value={status()}
              onChange={(next) => status.set(next)}
            />
            <Button label="New item" variant="primary" size="sm" />
          </>
        }
      />
    </View>
  );
}

mount(App);
