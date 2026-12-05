import { mount, signal, Text, View } from "nsh";
import { Avatar, AvatarGroup, AvatarGroupOverflow } from "astryx-nsh";

function App() {
  const selected = signal("None");
  return <View class="gap-3 p-6">
    <AvatarGroup size="md" label="Design team">
      <Avatar name="Ada Lovelace" onClick={() => selected.set("Ada Lovelace")} />
      <Avatar name="Grace Hopper" onClick={() => selected.set("Grace Hopper")} />
      <Avatar name="Alan Turing" onClick={() => selected.set("Alan Turing")} />
      <AvatarGroupOverflow count={4} onClick={() => selected.set("4 more members")} />
    </AvatarGroup>
    <Text>{"Selected: " + selected()}</Text>
  </View>;
}

mount(App);
