import { mount, View } from "nsh";
import { CodeBlock, SyntaxTheme, githubLight } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <SyntaxTheme theme={githubLight}>
        <CodeBlock
          code="const status = response.ok ? 'success' : 'error';"
          language="tsx"
          title="status.ts"
        />
      </SyntaxTheme>
    </View>
  );
}

mount(App);
