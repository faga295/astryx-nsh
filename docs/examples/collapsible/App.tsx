import { mount, View } from "nsh";
import { Collapsible } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Collapsible trigger="Build details" defaultIsOpen={false}>
    Last build took 12 seconds.
  </Collapsible>
</View>);
