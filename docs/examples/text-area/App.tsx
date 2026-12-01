import { mount, signal, Text, View } from "nsh";
import { TextArea } from "astryx-nsh";

function App() {
  const notes = signal("");
  return (
    <View class="gap-3 p-6">
      <TextArea
        label="Release notes"
        placeholder="What changed?"
        rows={4}
        maxLength={12}
        description="Summarize the changes for your team"
        value={notes()}
        onChange={(value) => notes.set(value)}
      />
      <Text>{`Draft: ${notes()}`}</Text>
      <TextArea
        label="Archived notes"
        value="Released"
        isDisabled
        disabledMessage="This release is archived"
      />
    </View>
  );
}
mount(App);
