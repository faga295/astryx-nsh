import { mount, View } from "nsh";
import { CodeBlock } from "astryx-nsh";

const code = `import { Button } from "astryx-nsh";

export function App() {
  return <Button label="Hello" variant="primary" />;
}`;

mount(() => (
  <View class="p-6">
    <CodeBlock code={code} language="tsx" hasCopyButton />
  </View>
));
