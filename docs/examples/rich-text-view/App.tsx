import { mount, View } from "nsh";
import { RichTextView, markdownToEditorStateJSON } from "astryx-nsh";

function App() {
  const value = markdownToEditorStateJSON(
    "## Architecture Note\n\nRichTextView renders **serialized Lexical JSON** using Astryx typography and `inline code`.",
  );
  return (
    <View class="p-6">
      <RichTextView value={value} />
    </View>
  );
}

mount(App);
