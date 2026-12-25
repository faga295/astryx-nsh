import { mount, View } from "nsh";
import { RichTextEditor, RichTextEditorSelectionToolbar } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <RichTextEditor
      label="Draft"
      defaultValue="Select any phrase here to format it inline."
      plugins={<RichTextEditorSelectionToolbar />}
    />
  </View>
));
