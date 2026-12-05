import { useState } from "react";
import {
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  VStack,
  Text,
} from "astryx-nsh";

export default function App() {
  const [detected, setDetected] = useState<string | null>(null);
  return (
    <VStack gap={3}>
      <RichTextEditor
        label="Announcement"
        placeholder="Type https://astryx.dev followed by a space…"
        plugins={
          <RichTextEditorAutoLinkPlugin onChange={(url) => setDetected(url ?? null)} />
        }
      />
      <Text size="small" color="secondary">
        Last auto-linked URL: {detected ?? "none"}
      </Text>
    </VStack>
  );
}
