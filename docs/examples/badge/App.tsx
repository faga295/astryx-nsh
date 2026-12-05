import { mount, View } from "nsh";
import { Badge } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Badge variant="success" label="Ready" />
  <Badge variant="purple" label="Design" />
  <Badge label={3} />
</View>);
