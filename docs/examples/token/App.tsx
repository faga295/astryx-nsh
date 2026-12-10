import { mount, View } from "nsh";
import { Icon, Stack, Token } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack direction="horizontal" gap={2} vAlign="center">
      <Token label="Default" />
      <Token label="Removable" color="blue" onRemove={() => {}} />
      <Token
        label="Design"
        color="purple"
        icon={<Icon icon="tag" size="sm" color="inherit" />}
      />
    </Stack>
  </View>
));
