import { mount, View } from "nsh";
import { RichTextEditor, RichTextEditorLinkPopoverPlugin } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <RichTextEditor
      label="References"
      defaultValue="Read the [Astryx docs](https://example.com) for details."
      plugins={<RichTextEditorLinkPopoverPlugin />}
    />
  </View>
));
