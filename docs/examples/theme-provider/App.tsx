import { mount, View } from "nsh";
import { Button, Card, Stack, Text, Theme, defineTheme } from "astryx-nsh";

const ocean = defineTheme({
  name: "ocean",
  tokens: {
    "--color-accent": ["#0077B6", "#48CAE4"],
    "--color-background-surface": ["#F0F8FF", "#0A1628"],
    "--color-background-card": ["#FFFFFF", "#10233B"],
    "--color-text-primary": ["#0A1317", "#FFFFFF"],
    "--radius-container": "16px",
  },
});

function Preview(props: { mode: "light" | "dark" | "system"; title: string }) {
  return (
    <Theme theme={ocean} mode={props.mode}>
      <Card padding={4} width={220}>
        <Stack direction="vertical" gap={3}>
          <Text type="body" weight="semibold">{props.title}</Text>
          <Button label="Primary action" variant="primary" size="sm" />
        </Stack>
      </Card>
    </Theme>
  );
}

function App() {
  return (
    <View class="p-6">
      <Stack direction="horizontal" gap={4} wrap="wrap" vAlign="center">
        <Preview mode="light" title="Light scope" />
        <Preview mode="dark" title="Dark scope" />
        <Preview mode="system" title="System scope" />
      </Stack>
      <Button label="Accent" variant="secondary" size="sm" />
    </View>
  );
}

mount(App);
