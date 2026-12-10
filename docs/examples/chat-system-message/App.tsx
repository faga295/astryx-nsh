import { mount, View } from "nsh";
import { ChatMessageList, ChatSystemMessage } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <ChatMessageList>
      <ChatSystemMessage variant="divider">March 15, 2026</ChatSystemMessage>
      <ChatSystemMessage>Alex joined the conversation</ChatSystemMessage>
      <ChatSystemMessage>Agent is thinking…</ChatSystemMessage>
      <ChatSystemMessage variant="divider">Today</ChatSystemMessage>
      <ChatSystemMessage>Conversation marked as resolved</ChatSystemMessage>
    </ChatMessageList>
  </View>
));
