import { mount, View } from "nsh";
import {
  Badge,
  Button,
  Card,
  Center,
  HStack,
  LayerProvider,
  Text,
  useLayer,
  useLayerContext,
  VStack,
} from "astryx-nsh";

function AnchoredSurface(props: { heading: string }) {
  const ctx = useLayerContext();
  const layer = useLayer({ mode: "context", lightDismiss: true });

  return (
    <Card padding={3}>
      <VStack gap={2}>
        <Text type="body" weight="bold">
          {props.heading}
        </Text>
        <HStack gap={2} align="center">
          <Badge
            label={`inset.blockStart: ${ctx?.inset?.blockStart ?? 0}pt`}
            variant="info"
          />
          <Badge
            label={`toast: ${ctx?.toastConfig.position ?? "bottomEnd"} (max ${ctx?.toastConfig.maxVisible ?? 3})`}
            variant="neutral"
          />
        </HStack>
        <View ref={layer.ref}>
          <Button
            label={layer.isOpen ? "Hide anchored layer" : "Show anchored layer"}
            onClick={() => (layer.isOpen ? layer.hide() : layer.show())}
          />
        </View>
        {layer.render(
          <Card padding={3}>
            <VStack gap={1}>
              <Text type="body" weight="bold">
                Layer content
              </Text>
              <Text type="supporting" color="secondary">
                Press Escape or click outside to dismiss.
              </Text>
            </VStack>
          </Card>,
          { placement: "below", alignment: "start", offset: 6 },
        )}
      </VStack>
    </Card>
  );
}

function App() {
  return (
    <View class="p-6">
      <LayerProvider
        inset={{ blockStart: 48 }}
        toast={{ position: "topEnd", maxVisible: 3 }}
      >
        <Center height={260}>
          <VStack gap={3} width={360}>
            <AnchoredSurface heading="Root LayerProvider" />
            <LayerProvider inset={{ blockStart: 16 }}>
              <AnchoredSurface heading="Nested LayerProvider (overrides inset, inherits toast)" />
            </LayerProvider>
          </VStack>
        </Center>
      </LayerProvider>
    </View>
  );
}

mount(App);
