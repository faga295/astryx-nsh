import { mount, signal, View } from "nsh";
import {
  Button,
  CheckboxIndicator,
  HStack,
  Text,
  VStack,
  type IndicatorState,
} from "astryx-nsh";

const STATES: IndicatorState<"multiSelection">[] = [
  "unchecked",
  "checked",
  "indeterminate",
];

function App() {
  const index = signal(1);
  const current = () => STATES[index() % STATES.length];

  return (
    <View class="p-6">
      <VStack gap={4}>
        <HStack gap={3} align="center">
          <Button
            label="Cycle state"
            onClick={() => index.set((index() + 1) % STATES.length)}
          />
          <CheckboxIndicator state={current()} />
          <Text type="body" color="secondary">
            {current()}
          </Text>
        </HStack>
        <HStack gap={4} align="center">
          <HStack gap={2} align="center">
            <CheckboxIndicator state="unchecked" size="sm" />
            <CheckboxIndicator state="checked" size="sm" />
            <CheckboxIndicator state="indeterminate" size="sm" />
            <Text type="supporting">sm</Text>
          </HStack>
          <HStack gap={2} align="center">
            <CheckboxIndicator state="unchecked" size="md" />
            <CheckboxIndicator state="checked" size="md" />
            <CheckboxIndicator state="indeterminate" size="md" />
            <Text type="supporting">md</Text>
          </HStack>
          <HStack gap={2} align="center">
            <CheckboxIndicator state="unchecked" isDisabled />
            <CheckboxIndicator state="checked" isDisabled />
            <CheckboxIndicator state="indeterminate" isDisabled />
            <Text type="supporting">disabled</Text>
          </HStack>
        </HStack>
      </VStack>
    </View>
  );
}

mount(App);
