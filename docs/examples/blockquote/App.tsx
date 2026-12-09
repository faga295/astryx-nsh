import { mount, View } from "nsh";
import { Blockquote } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Blockquote cite="Steve Jobs">
      Design is not just what it looks like and feels like. Design is how it
      works.
    </Blockquote>
  </View>
));
