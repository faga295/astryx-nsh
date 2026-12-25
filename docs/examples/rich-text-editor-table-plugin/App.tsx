import { mount, View } from "nsh";
import { RichTextEditor, RichTextEditorTablePlugin } from "astryx-nsh";

const initialTable = `| Name | Role |
| --- | --- |
| Alice | Maintainer |
| Bob | Reviewer |`;

mount(() => (
  <View class="p-6">
    <RichTextEditor
      label="Team roster"
      defaultValue={initialTable}
      plugins={<RichTextEditorTablePlugin hasCellMerge />}
    />
  </View>
));
