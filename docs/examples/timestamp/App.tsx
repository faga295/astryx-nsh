import { mount, View } from "nsh";
import { Timestamp } from "astryx-nsh";

function App() {
  return <View><Timestamp value="2026-03-08T10:00:00Z" timezoneID="America/Los_Angeles"
    format="date_time" isTimezoneShown tooltipEntries={[
      {label:"UTC", timezoneID:"UTC", format:"system_date_time", isCopyable:true},
    ]} /></View>;
}
mount(App);
