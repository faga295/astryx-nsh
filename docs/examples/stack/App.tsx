import { mount, View } from "nsh";
import { HStack, Token, VStack } from "astryx-nsh";

function App() {
  return (
    <View class="p-6">
      <HStack gap={10} hAlign="center" wrap="wrap">
        <HStack gap={2} vAlign="center">
          <Token label="Horizontal" />
          <Token label="Horizontal" />
          <Token label="Horizontal" />
        </HStack>
        <VStack gap={2}>
          <Token label="Vertical" />
          <Token label="Vertical" />
          <Token label="Vertical" />
        </VStack>
      </HStack>
    </View>
  );
}

mount(App);
