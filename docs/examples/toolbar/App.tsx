import { mount, View } from "nsh";
import { Toolbar, Button } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Toolbar label="Editor" startContent={<Button label="Undo" />} endContent={<Button label="Publish" />} />
</View>);
