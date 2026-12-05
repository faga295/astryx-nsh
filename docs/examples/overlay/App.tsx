import { mount, View } from "nsh";
import { Overlay } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Overlay content="Draft" position="bottom" align="start">Document preview</Overlay>
</View>);
