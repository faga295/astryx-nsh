import { mount, View } from "nsh";
import { ChatMessageList, ChatSystemMessage } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ChatMessageList>
      <ChatSystemMessage variant="divider">March 15, 2026</ChatSystemMessage>
      <ChatSystemMessage>Alex joined the conversation</ChatSystemMessage>
    </ChatMessageList>
  </View>
));
