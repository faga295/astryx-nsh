import { useState } from "react";
import { DateInput, VStack, Text } from "astryx-nsh";

export default function App() {
  const [date, setDate] = useState<string | undefined>("2026-04-12");
  return (
    <VStack gap={3}>
      <DateInput
        label="Launch date"
        value={date}
        min="2026-01-01"
        max="2026-12-31"
        hasClear
        onChange={setDate}
      />
      <Text size="small" color="secondary">
        ISO value: {date ?? "none"}
      </Text>
    </VStack>
  );
}
