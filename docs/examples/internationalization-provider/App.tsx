import { mount, signal, View } from "nsh";
import {
  InternationalizationProvider,
  SegmentedControl,
  SegmentedControlItem,
  Selector,
  VStack,
} from "astryx-nsh";

type Locale = "en" | "zh-CN";

function App() {
  const locale = signal<Locale>("en");
  const value = signal<string | null>(null);
  return (
    <View class="p-6">
      <InternationalizationProvider locale={locale()}>
        <VStack gap={4} hAlign="start">
          <SegmentedControl
            label="Language"
            value={locale()}
            onChange={(next) => locale.set(next as Locale)}
            size="sm"
          >
            <SegmentedControlItem value="en" label="EN" />
            <SegmentedControlItem value="zh-CN" label="中文" />
          </SegmentedControl>
          <Selector
            width={300}
            label="Billing region"
            options={[
              { value: "americas", label: "Americas" },
              { value: "emea", label: "EMEA" },
              { value: "apac", label: "APAC" },
            ]}
            value={value()}
            onChange={(next) => value.set(next)}
            hasClear
          />
        </VStack>
      </InternationalizationProvider>
    </View>
  );
}

mount(App);
