import { useState } from "react";
import {
  RichTextEditor,
  RichTextEditorToolbar,
  RichTextEditorAutoLinkPlugin,
  VStack,
  Text,
  editorStateJSONToMarkdown,
  markdownToEditorStateJSON,
} from "astryx-nsh";

export default function App() {
  const [json, setJson] = useState(() =>
    markdownToEditorStateJSON("Ship **clean** release notes."),
  );

  return (
    <VStack gap={3}>
      <RichTextEditor
        label="Release notes"
        defaultValue={json}
        toolbar={<RichTextEditorToolbar />}
        plugins={<RichTextEditorAutoLinkPlugin />}
        showPreview
        onChange={setJson}
      />
      <Text size="small" color="secondary">
        Markdown: {editorStateJSONToMarkdown(json)}
      </Text>
    </VStack>
  );
}
