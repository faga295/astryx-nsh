import { mount, signal, Text, View } from "nsh";
import { Tab, TabList, TabMenu } from "astryx-nsh";

function App() {
  const page = signal("inbox");
  return <View class="p-4 gap-4">
    <TabList value={page()} onChange={page.set} accessibilityLabel="Workspace" hasDivider>
      <Tab value="inbox" label="Inbox" />
      <Tab value="sent" label="Sent" />
      <TabMenu label="More" options={[{ value: "drafts", label: "Drafts" }, { value: "archive", label: "Archive" }]} />
    </TabList>
    <Text>{page()}</Text>
  </View>;
}
mount(App);
