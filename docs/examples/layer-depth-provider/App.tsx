import { mount, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  Center,
  HStack,
  LayerDepthProvider,
  LayerProvider,
  Text,
  useLayer,
  useLayerDismissal,
  VStack,
} from "astryx-nsh";

function InnerLayerDemo() {
  const inner = useLayer({ mode: "context", lightDismiss: true });

  useLayerDismissal({
    get isActive() {
      return inner.isOpen;
    },
    onDismiss: () => inner.hide(),
  });

  return (
    <VStack gap={2}>
      <View ref={inner.ref}>
        <Button
          label={inner.isOpen ? "Close inner layer" : "Open inner layer"}
          onClick={() => (inner.isOpen ? inner.hide() : inner.show())}
        />
      </View>
      {inner.render(
        <Card padding={3}>
          <VStack gap={2} width={280}>
            <HStack gap={2} align="center">
              <Badge label="Depth 1" variant="info" />
              <Text type="body" weight="bold">
                Inner custom layer
              </Text>
            </HStack>
            <Text type="supporting" color="secondary">
              Press Escape to dismiss this inner layer while keeping the outer layer open.
            </Text>
            <Button label="Close inner layer" size="sm" onClick={() => inner.hide()} />
          </VStack>
        </Card>,
        { placement: "below", alignment: "start", offset: 8, role: "dialog", "aria-label": "Inner custom layer" },
      )}
    </VStack>
  );
}

function NestedLayersExample() {
  const outer = useLayer({ mode: "context", lightDismiss: true });

  useLayerDismissal({
    get isActive() {
      return outer.isOpen;
    },
    onDismiss: () => outer.hide(),
  });

  return (
    <Center height={260}>
      <VStack gap={3} align="center">
        <View ref={outer.ref}>
          <Button
            label={outer.isOpen ? "Hide outer layer" : "Open outer layer"}
            onClick={() => (outer.isOpen ? outer.hide() : outer.show())}
          />
        </View>
        {outer.render(
          <Card padding={3}>
            <VStack gap={3} width={340}>
              <HStack gap={2} align="center">
                <Badge label="Depth 0" variant="neutral" />
                <Text type="body" weight="bold">
                  Outer custom layer
                </Text>
              </HStack>
              <Text type="supporting" color="secondary">
                Open the nested layer below, then press Escape twice to dismiss inner first, then outer.
              </Text>
              <LayerDepthProvider>
                <InnerLayerDemo />
              </LayerDepthProvider>
              <Button
                label="Close outer layer"
                variant="ghost"
                size="sm"
                onClick={() => outer.hide()}
              />
            </VStack>
          </Card>,
          { placement: "below", alignment: "center", offset: 8, role: "dialog", "aria-label": "Outer custom layer" },
        )}
      </VStack>
    </Center>
  );
}

function App() {
  return (
    <View class="p-6">
      <LayerProvider>
        <NestedLayersExample />
      </LayerProvider>
    </View>
  );
}

mount(App);
