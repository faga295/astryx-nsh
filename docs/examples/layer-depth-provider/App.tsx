import { mount, signal, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  HStack,
  LayerDepthProvider,
  LayerProvider,
  Text,
  useLayerDismissal,
  VStack,
} from "astryx-nsh";

function InnerLayer(props: { onClose: () => void }) {
  useLayerDismissal({
    isActive: true,
    onDismiss: props.onClose,
  });

  return (
    <Card padding={3}>
      <VStack gap={2}>
        <HStack gap={2} align="center">
          <Badge label="Depth 1" variant="info" />
          <Text type="body" weight="bold">
            Inner custom layer
          </Text>
        </HStack>
        <Text type="supporting" color="secondary">
          Press Escape to dismiss this inner layer while keeping the outer layer open.
        </Text>
        <Button label="Close inner layer" onClick={props.onClose} />
      </VStack>
    </Card>
  );
}

function OuterLayer(props: { onClose: () => void }) {
  const innerOpen = signal(false);

  useLayerDismissal({
    isActive: true,
    onDismiss: props.onClose,
  });

  return (
    <Card padding={3}>
      <VStack gap={3}>
        <HStack gap={2} align="center">
          <Badge label="Depth 0" variant="neutral" />
          <Text type="body" weight="bold">
            Outer custom layer
          </Text>
        </HStack>
        <HStack gap={2}>
          <Button
            label={innerOpen() ? "Close inner layer" : "Open inner layer"}
            onClick={() => innerOpen.set(!innerOpen())}
          />
          <Button
            label="Close outer layer"
            variant="ghost"
            onClick={props.onClose}
          />
        </HStack>
        <LayerDepthProvider>
          {innerOpen() ? (
            <InnerLayer onClose={() => innerOpen.set(false)} />
          ) : null}
        </LayerDepthProvider>
      </VStack>
    </Card>
  );
}

function App() {
  const outerOpen = signal(true);

  return (
    <View class="p-6">
      <LayerProvider>
        <VStack gap={3} width={380}>
          <Button
            label={outerOpen() ? "Hide outer layer" : "Open outer layer"}
            onClick={() => outerOpen.set(!outerOpen())}
          />
          {outerOpen() ? (
            <OuterLayer onClose={() => outerOpen.set(false)} />
          ) : null}
        </VStack>
      </LayerProvider>
    </View>
  );
}

mount(App);
