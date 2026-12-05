import { mount, View } from "nsh";
import { Tooltip, Button } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Tooltip content="Save this document"><Button label="Save" /></Tooltip>
</View>);
