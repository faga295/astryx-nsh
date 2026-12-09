import { mount, View } from "nsh";
import { Button, ButtonGroup } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ButtonGroup label="Actions">
      <Button label="Copy" variant="secondary" />
      <Button label="Paste" variant="secondary" />
      <Button label="Delete" variant="secondary" />
    </ButtonGroup>
  </View>
));
