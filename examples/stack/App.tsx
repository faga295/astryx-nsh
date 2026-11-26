import { mount, signal, Text, View } from "nsh";
import { Button, Stack, StackItem } from "astryx-nsh";

function App() {
  const vertical = signal(false);
  const saved = signal(false);
  return (
    <View class="flex-1 p-6">
      <Stack as="section" gap={3}>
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
          <StackItem>
            <Button
              label="Change layout"
              size="sm"
              width={144}
              onClick={() => vertical.set(!vertical())}
            />
          </StackItem>
          <StackItem>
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
        <Stack height={42} isScrollable>
          <View style={{ height: 64, flexShrink: 0 }}>
            <Text>Stack viewport start</Text>
          </View>
          <Text>Stack viewport end</Text>
        </Stack>
        <Stack height={42}>
          <StackItem size="fill" isScrollable>
            <View style={{ height: 64, flexShrink: 0 }}>
              <Text>Item viewport start</Text>
            </View>
            <Text>Item viewport end</Text>
          </StackItem>
        </Stack>
      </Stack>
    </View>
  );
}

mount(App);
