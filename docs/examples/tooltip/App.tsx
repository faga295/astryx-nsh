import { mount, View } from "nsh";
import { Button, Tooltip } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Tooltip content="Helpful tooltip text">
      <Button label="Hover me" variant="secondary" />
    </Tooltip>
  </View>
));
