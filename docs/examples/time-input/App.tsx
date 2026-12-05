import { useState } from "react";
import { TimeInput, VStack, Text } from "astryx-nsh";

export default function App() {
  const [time, setTime] = useState<string | undefined>("09:30");
  return (
    <VStack gap={3}>
      <TimeInput
        label="Daily standup"
        value={time}
        hourFormat="12h"
        increment={15}
        hasClear
        onChange={setTime}
      />
      <Text size="small" color="secondary">
        ISO time: {time ?? "none"}
      </Text>
    </VStack>
  );
}
