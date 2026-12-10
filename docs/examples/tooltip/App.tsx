import { mount, View } from "nsh";
import { Button, Tooltip } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Tooltip content="This is a helpful tooltip" placement="above">
      <Button label="Hover me" />
    </Tooltip>
  </View>
));
