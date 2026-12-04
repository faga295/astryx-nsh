import { mount, View } from "nsh";
import { ChatMessageMetadata } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <ChatMessageMetadata timestamp="09:41" status="sent" />
  <ChatMessageMetadata footer="Edited" status="read" />
</View>);
