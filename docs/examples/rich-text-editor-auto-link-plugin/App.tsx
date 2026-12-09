import { mount, View } from "nsh";
import { RichTextEditor, RichTextEditorAutoLinkPlugin } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <RichTextEditor
      label="Notes"
      placeholder="Type https://example.com followed by a space"
      plugins={<RichTextEditorAutoLinkPlugin />}
    />
  </View>
));
