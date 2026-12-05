import { mount, signal, View } from "nsh";
import {
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  RichTextEditorToolbar,
  Text,
  VStack,
  editorStateJSONToMarkdown,
  markdownToEditorStateJSON,
} from "astryx-nsh";

function App() {
  const initial = markdownToEditorStateJSON("Ship **clean** release notes.");
  const json = signal(initial);
  return (
    <View class="p-6">
      <VStack gap={3}>
        <RichTextEditor
          label="Release notes"
          defaultValue={initial}
          toolbar={<RichTextEditorToolbar />}
          plugins={<RichTextEditorAutoLinkPlugin />}
          showPreview
          onChange={(next) => json.set(next)}
        />
        <Text size="sm" color="secondary">
          {`Markdown: ${editorStateJSONToMarkdown(json())}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
