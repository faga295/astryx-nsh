import { mount, signal, Text, View } from "nsh";
import { Button, Stack, StackItem } from "astryx-nsh";

function App() {
  const vertical = signal(false);
  const saved = signal(false);
  return (
    <View class="flex-1 p-6">
      <Stack gap={3}>
        <Stack
          direction={vertical() ? "vertical" : "horizontal"}
          align="center"
          gap={1.5}
          padding={2}
          paddingInlineStart={3}
          width={272}
          maxWidth="100%"
          wrap="wrap"
        >
          <StackItem crossAlignSelf="center">
            <Button
              label="Change layout"
              size="sm"
              width={144}
              onClick={() => vertical.set(!vertical())}
            />
          </StackItem>
          <StackItem crossAlignSelf="center">
            <Button
              label="Save layout"
              size="lg"
              variant="primary"
              width={98}
              onClick={() => saved.set(true)}
            />
          </StackItem>
        </Stack>
        <Text>{vertical() ? "Vertical layout" : "Horizontal layout"}</Text>
        <Text>{saved() ? "Layout saved" : "Layout draft"}</Text>
      </Stack>
    </View>
  );
}

mount(App);
