import { mount, View } from "nsh";
import { ButtonGroup, Button } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <ButtonGroup label="History"><Button label="Undo" /><Button label="Redo" /></ButtonGroup>
</View>);
