import { mount, View } from "nsh";
import { CodeBlock, oneDarkPro, Stack, SyntaxTheme, Text } from "astryx-nsh";

const sampleCode = `async function save() {
  await api.update(values);
  toast.show('Saved');
}`;

function App() {
  return (
    <View class="p-6">
      <SyntaxTheme theme={oneDarkPro}>
        <Stack direction="vertical" gap={2} width={360} maxWidth="100%">
          <Text type="supporting" weight="bold" color="secondary">
            One Dark Pro preset
          </Text>
          <CodeBlock code={sampleCode} language="tsx" />
        </Stack>
      </SyntaxTheme>
    </View>
  );
}

mount(App);
