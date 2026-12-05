import { useState } from "react";
import {
  Calendar,
  VStack,
  Text,
  type CalendarValue,
} from "astryx-nsh";

export default function App() {
  const [date, setDate] = useState<CalendarValue>("2026-03-15");
  return (
    <VStack gap={3}>
      <Calendar
        value={date}
        hasWeekNumbers
        onChange={setDate}
      />
      <Text size="small" color="secondary">
        Selected: {typeof date === "string" ? date : `${date.start} – ${date.end}`}
      </Text>
    </VStack>
  );
}
