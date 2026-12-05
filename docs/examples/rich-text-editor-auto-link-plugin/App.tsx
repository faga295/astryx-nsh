import { mount, signal, View } from "nsh";
import {
  RichTextEditor,
  RichTextEditorAutoLinkPlugin,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const detected = signal<string | null>(null);
  return (
    <View class="p-6">
      <VStack gap={3}>
        <RichTextEditor
          label="Announcement"
          placeholder="Type https://astryx.dev followed by a space…"
          plugins={
            <RichTextEditorAutoLinkPlugin
              onChange={(url) => detected.set(url ?? null)}
            />
          }
        />
        <Text size="sm" color="secondary">
          {`Last auto-linked URL: ${detected() ?? "none"}`}
        </Text>
      </VStack>
    </View>
  );
}

mount(App);
