import { mount, View } from "nsh";
import { Button, OverflowList } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <OverflowList behavior="observeParent">
      <Button label="Overview" variant="secondary" />
      <Button label="Activity" variant="secondary" />
      <Button label="Settings" variant="secondary" />
      <Button label="Members" variant="secondary" />
      <Button label="Billing" variant="secondary" />
    </OverflowList>
  </View>
));
