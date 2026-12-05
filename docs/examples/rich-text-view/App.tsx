import { useMemo } from "react";
import { RichTextView, markdownToEditorStateJSON } from "astryx-nsh";

export default function App() {
  const value = useMemo(
    () =>
      markdownToEditorStateJSON(
        "## Architecture Note\n\nRichTextView renders **serialized Lexical JSON** using Astryx typography and `inline code`.",
      ),
    [],
  );

  return <RichTextView value={value} />;
}
