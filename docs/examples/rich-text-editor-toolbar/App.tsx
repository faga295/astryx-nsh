import { useState } from "react";
import {
  RichTextEditor,
  RichTextEditorToolbar,
  VStack,
  Text,
  editorStateJSONToMarkdown,
} from "astryx-nsh";

export default function App() {
  const [md, setMd] = useState("Format this line");
  return (
    <VStack gap={3}>
      <RichTextEditor
        label="Summary"
        defaultValue={md}
        toolbar={<RichTextEditorToolbar />}
        onChange={(json) => setMd(editorStateJSONToMarkdown(json))}
      />
      <Text size="small" color="secondary">
        Output: {md}
      </Text>
    </VStack>
  );
}
