import { mount, signal, Text, View } from "nsh";
import {
  Button,
  CodeBlock,
  SyntaxTheme,
  dracula,
  githubLight,
  oneDarkPro,
  useSyntaxTheme,
  type SyntaxThemeDefinition,
} from "astryx-nsh";

const snippet = `pub fn greet(name: &str) -> String {
    let count = 3;
    format!("Hello, {name}! ({count})")
}
`;

const presets: Array<{ label: string; theme: SyntaxThemeDefinition }> = [
  { label: "One Dark Pro", theme: oneDarkPro },
  { label: "Dracula", theme: dracula },
  { label: "GitHub Light", theme: githubLight },
];

function ThemeInfo() {
  return (
    <Text>
      {(() => {
        const active = useSyntaxTheme();
        return active
          ? `Theme: ${active.name} · Keyword: ${active.token("keyword")}`
          : "Theme: default";
      })()}
    </Text>
  );
}

function App() {
  const active = signal<SyntaxThemeDefinition>(oneDarkPro);

  return (
    <View class="gap-4 p-6">
      <View class="flex-row gap-2">
        {presets.map((preset) => (
          <Button
            label={preset.label}
            variant={active().name === preset.theme.name ? "primary" : "secondary"}
            onClick={() => active.set(preset.theme)}
          />
        ))}
      </View>
      <SyntaxTheme theme={active()}>
        <View class="gap-3">
          <ThemeInfo />
          <CodeBlock
            code={snippet}
            language="rust"
            title="greet.rs"
            hasLineNumbers
          />
        </View>
      </SyntaxTheme>
    </View>
  );
}

mount(App);
