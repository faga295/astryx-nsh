import { mount, View } from "nsh";
import {
  Button,
  Card,
  Center,
  LayerProvider,
  Text,
  useLayer,
  VStack,
} from "astryx-nsh";

function LayerExample() {
  const layer = useLayer({ mode: "context", lightDismiss: true });

  return (
    <Center height={220}>
      <View ref={layer.ref}>
        <Button
          label={layer.isOpen ? "Hide layer" : "Show layer"}
          onClick={() => (layer.isOpen ? layer.hide() : layer.show())}
        />
      </View>
      {layer.render(
        <Card padding={3}>
          <VStack gap={1}>
            <Text type="body" weight="bold">
              Anchored content
            </Text>
            <Text type="body" color="secondary">
              useLayer provides positioning; you own semantics and surface.
            </Text>
          </VStack>
        </Card>,
        { placement: "below", alignment: "center" },
      )}
    </Center>
  );
}

function App() {
  return (
    <View class="p-6">
      <LayerProvider>
        <LayerExample />
      </LayerProvider>
    </View>
  );
}

mount(App);
