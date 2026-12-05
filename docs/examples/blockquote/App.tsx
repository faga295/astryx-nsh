import { mount, View } from "nsh";
import { Blockquote } from "astryx-nsh";

mount(() => <View class="p-6">
  <Blockquote cite="Edsger W. Dijkstra">
    Simplicity is prerequisite for reliability.
  </Blockquote>
</View>);
