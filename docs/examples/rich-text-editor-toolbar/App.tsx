import { mount, View } from "nsh";
import { RichTextEditor, RichTextEditorToolbar } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <RichTextEditor
      label="Summary"
      defaultValue="Format this line"
      toolbar={<RichTextEditorToolbar />}
    />
  </View>
));
