import { mount, signal, Text, View } from "nsh";
import { Button, Stack, StackItem } from "astryx-nsh";

function App() {
  const vertical = signal(false);
  const saved = signal(false);
  const scrolling = signal(true);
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
        <Button label="Toggle scrolling" onClick={() => scrolling.set(!scrolling())} />
        <Stack height={42} isScrollable accessibilityLabel="Fitting viewport">
          <Text>Fits</Text>
        </Stack>
        {scrolling() ? <ScrollExamples key="on" enabled /> : <ScrollExamples key="off" enabled={false} />}
      </Stack>
    </View>
  );
}

function ScrollExamples(props: { enabled: boolean }) {
  return (
    <View class="gap-3">
      <Stack height={42} isScrollable={props.enabled} accessibilityLabel="Vertical viewport">
        <View style={{ height: 64, flexShrink: 0 }}>
          <Text>Stack viewport start</Text>
        </View>
        <Button label="Stack viewport end" />
      </Stack>
      <Stack height={42}>
        <StackItem size="fill" isScrollable={props.enabled} accessibilityLabel="Item viewport">
          <View style={{ height: 64, flexShrink: 0 }}>
            <Text>Item viewport start</Text>
          </View>
          <Button label="Item viewport end" />
        </StackItem>
      </Stack>
      <Stack direction="horizontal" width={120} isScrollable={props.enabled} accessibilityLabel="Horizontal viewport">
        <View style={{ width: 160, flexShrink: 0 }}>
          <Text>Horizontal start</Text>
        </View>
        <Button label="Horizontal end" />
      </Stack>
    </View>
  );
}

mount(App);
