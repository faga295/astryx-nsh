import { mount, signal, Text, View } from "nsh";
import { Button, CodeBlock } from "astryx-nsh";

const source = '@@ -41 +41 @@\n-let label = "旧";\n+let label = "新";\n';

function App() {
  const message = signal("Ready");
  return (
    <View class="gap-3 p-6">
      <CodeBlock
        code={source}
        language="rust"
        title="labels.rs"
        isDiff
        hasLineNumbers
        startLineNumber={40}
        highlightLines={[42]}
        isCollapsible
        collapsibleThreshold={3}
        endContent={<Button label="Review" onClick={() => message.set("Reviewed")} />}
        onCopy={() => message.set("Source copied")}
      />
      <Text>{message()}</Text>
    </View>
  );
}

mount(App);
