import { useState } from "react";
import { DateTimeInput, VStack, Text } from "astryx-nsh";

export default function App() {
  const [dateTime, setDateTime] = useState<string | undefined>(
    "2026-08-10T09:00",
  );
  return (
    <VStack gap={3}>
      <DateTimeInput
        label="Release window"
        value={dateTime}
        hourFormat="24h"
        timeOptionInterval={30}
        hasClear
        onChange={setDateTime}
      />
      <Text size="small" color="secondary">
        ISO datetime: {dateTime ?? "none"}
      </Text>
    </VStack>
  );
}
