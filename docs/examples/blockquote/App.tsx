import { mount, View } from "nsh";
import { Blockquote, Stack } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Stack direction="vertical" gap={4} width={500} maxWidth="100%">
      <Blockquote>
        Design is not just what it looks like and feels like. Design is how it
        works.
      </Blockquote>
      <Blockquote cite="Steve Jobs">
        The people who are crazy enough to think they can change the world are
        the ones who do.
      </Blockquote>
    </Stack>
  </View>
));
