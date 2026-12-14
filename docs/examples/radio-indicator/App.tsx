import { mount, signal, View } from "nsh";
import { Button, HStack, RadioIndicator, Text, VStack } from "astryx-nsh";

function App() {
  const checked = signal(true);

  return (
    <View class="p-6">
      <VStack gap={4}>
        <HStack gap={3} align="center">
          <Button
            label={checked() ? "Switch to unchecked" : "Switch to checked"}
            onClick={() => checked.set(!checked())}
          />
          <RadioIndicator state={checked() ? "checked" : "unchecked"} />
          <Text type="body" color="secondary">
            {checked() ? "checked" : "unchecked"}
          </Text>
        </HStack>
        <HStack gap={4} align="center">
          <HStack gap={2} align="center">
            <RadioIndicator state="unchecked" size="sm" />
            <RadioIndicator state="checked" size="sm" />
            <Text type="supporting">sm</Text>
          </HStack>
          <HStack gap={2} align="center">
            <RadioIndicator state="unchecked" size="md" />
            <RadioIndicator state="checked" size="md" />
            <Text type="supporting">md</Text>
          </HStack>
          <HStack gap={2} align="center">
            <RadioIndicator state="unchecked" isDisabled />
            <RadioIndicator state="checked" isDisabled />
            <Text type="supporting">disabled</Text>
          </HStack>
        </HStack>
      </VStack>
    </View>
  );
}

mount(App);
