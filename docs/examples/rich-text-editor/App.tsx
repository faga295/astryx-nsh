import { mount, signal, View } from "nsh";
import {
  RichTextEditor,
  RichTextEditorToolbar,
  markdownToEditorStateJSON,
} from "astryx-nsh";

function App() {
  const value = signal(
    markdownToEditorStateJSON("Write **formatted** notes here."),
  );
  return (
    <View class="p-6">
      <RichTextEditor
        label="Notes"
        value={value()}
        toolbar={<RichTextEditorToolbar />}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
