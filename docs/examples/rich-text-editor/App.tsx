import { mount, View } from "nsh";
import { RichTextEditor, RichTextEditorToolbar } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <View style={{ width: 480, maxWidth: "100%" }}>
      <RichTextEditor
        label="Release notes"
        description="Capture formatted context for your team."
        placeholder="Write an update…"
        toolbar={<RichTextEditorToolbar />}
        minHeight={112}
      />
    </View>
  </View>
));
