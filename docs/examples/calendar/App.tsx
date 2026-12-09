import { mount, signal, View } from "nsh";
import { Calendar, type CalendarValue } from "astryx-nsh";

function App() {
  const value = signal<CalendarValue>("2026-04-15");

  return (
    <View class="p-6">
      <Calendar
        mode="single"
        value={value()}
        onChange={(next) => value.set(next)}
      />
    </View>
  );
}

mount(App);
