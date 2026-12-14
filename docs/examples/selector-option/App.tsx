import { mount, signal, View } from "nsh";
import {
  Badge,
  Card,
  Selector,
  SelectorOption,
  Text,
  VStack,
  type SelectorOptionData,
} from "astryx-nsh";

const ENVIRONMENTS: SelectorOptionData[] = [
  {
    value: "production",
    label: "Production",
    description: "us-east-1 · live traffic",
    icon: "rocket",
  },
  {
    value: "staging",
    label: "Staging",
    description: "eu-west-1 · release verification",
    icon: "shield",
  },
  {
    value: "sandbox",
    label: "Sandbox",
    description: "local · isolated test data",
    icon: "wrench",
  },
];

function App() {
  const value = signal<string | null>("production");

  return (
    <View class="p-6">
      <VStack gap={4} width={340}>
        <Selector
          label="Deploy target"
          controlStyle={{ width: 340 }}
          options={ENVIRONMENTS}
          value={value()}
          onChange={(next) => value.set(next)}
          renderOption={(option) => (
            <SelectorOption
              label={option.label ?? option.value}
              description={option.description}
              icon={option.icon}
              layout="stacked"
              endContent={
                option.value === "production" ? (
                  <Badge label="Live" variant="success" />
                ) : undefined
              }
            />
          )}
          renderValue={(option) => (
            <SelectorOption
              label={option.label ?? option.value}
              description={option.description}
              icon={option.icon}
              layout="inline"
            />
          )}
        />
        <Card padding={3}>
          <VStack gap={3}>
            <Text type="supporting" color="secondary">
              Direct layout comparison (stacked vs inline)
            </Text>
            <SelectorOption
              label="Stacked layout"
              description="Description sits on its own line"
              icon="rocket"
              layout="stacked"
              endContent={<Badge label="Default" variant="neutral" />}
            />
            <SelectorOption
              label="Inline layout"
              description="Fits compact single-line triggers"
              icon="shield"
              layout="inline"
            />
          </VStack>
        </Card>
      </VStack>
    </View>
  );
}

mount(App);
