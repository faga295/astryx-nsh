import { mount, signal, View } from "nsh";
import {
  Button,
  CheckIndicator,
  HStack,
  Icon,
  Text,
  VStack,
} from "astryx-nsh";

function App() {
  const checked = signal(true);

  return (
    <View class="p-6">
      <VStack gap={4}>
        <HStack gap={3} align="center">
          <Button
            label={checked() ? "Mark unchecked" : "Mark checked"}
            onClick={() => checked.set(!checked())}
          />
          <CheckIndicator state={checked() ? "checked" : "unchecked"} />
          <Text type="body" color="secondary">
            {checked() ? "checked" : "unchecked"}
          </Text>
        </HStack>
        <HStack gap={4} align="center">
          <HStack gap={2} align="center">
            <CheckIndicator state="checked" size="sm" />
            <Text type="supporting">sm</Text>
          </HStack>
          <HStack gap={2} align="center">
            <CheckIndicator state="checked" size="md" />
            <Text type="supporting">md</Text>
          </HStack>
          <HStack gap={2} align="center">
            <CheckIndicator state="checked" isDisabled />
            <Text type="supporting">disabled</Text>
          </HStack>
          <HStack gap={2} align="center">
            <CheckIndicator state="unchecked">
              <Icon icon="star" size="sm" color="accent" />
            </CheckIndicator>
            <Text type="supporting">custom child</Text>
          </HStack>
        </HStack>
      </VStack>
    </View>
  );
}

mount(App);
