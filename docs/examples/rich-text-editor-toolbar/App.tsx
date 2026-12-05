import { mount, signal, View } from "nsh";
import {
  RichTextEditor,
  RichTextEditorToolbar,
  Text,
  VStack,
  editorStateJSONToMarkdown,
} from "astryx-nsh";

function App() {
  const md = signal("Format this line");
  return (
    <View class="p-6">
      <VStack gap={3}>
        <RichTextEditor
          label="Summary"
          defaultValue="Format this line"
          toolbar={<RichTextEditorToolbar />}
          onChange={(json) => md.set(editorStateJSONToMarkdown(json))}
        />
        <Text size="sm" color="secondary">
          {`Output: ${md()}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
