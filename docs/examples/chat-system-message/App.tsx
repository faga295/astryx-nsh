import { mount, View } from "nsh";
import { ChatSystemMessage, Icon } from "astryx-nsh";
mount(() => <View class="gap-3 p-4">
  <ChatSystemMessage variant="divider">Today</ChatSystemMessage>
  <ChatSystemMessage icon={<Icon icon="check" />}>Alex joined the conversation</ChatSystemMessage>
</View>);
