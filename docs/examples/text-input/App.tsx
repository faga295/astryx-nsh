import { mount, signal, Text, View } from "nsh";
import { TextInput } from "astryx-nsh";

function App() {
  const query = signal("");
  const submitted = signal("");
  return (
    <View class="gap-3 p-6">
      <TextInput
        label="Search projects"
        type="search"
        startIcon="search"
        hasClear
        htmlName="query"
        placeholder="Project name"
        enterKeyHint="search"
        value={query()}
        onChange={(value) => query.set(value)}
        onEnter={() => submitted.set(query())}
      />
      <Text>{`Query: ${query()}`}</Text>
      <Text>{`Submitted: ${submitted()}`}</Text>
      <TextInput label="Account" value="Project owner" isReadOnly />
    </View>
  );
}
mount(App);
