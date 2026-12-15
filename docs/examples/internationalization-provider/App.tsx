import { mount, signal, View } from "nsh";
import {
  InternationalizationProvider,
  SegmentedControl,
  SegmentedControlItem,
  Selector,
  Stack,
} from "astryx-nsh";

type Locale = "en" | "zh-CN" | "fr";

function App() {
  const locale = signal<Locale>("en");
  const value = signal<string | null>(null);
  return (
    <View class="p-6">
      <InternationalizationProvider locale={locale()}>
        <Stack direction="vertical" gap={4} hAlign="center">
          <SegmentedControl
            label="Language"
            value={locale()}
            onChange={(next) => locale.set(next as Locale)}
            size="sm"
          >
            <SegmentedControlItem value="en" label="EN" />
            <SegmentedControlItem value="zh-CN" label="中文" />
            <SegmentedControlItem value="fr" label="FR" />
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
        </Stack>
      </InternationalizationProvider>
    </View>
  );
}

mount(App);
