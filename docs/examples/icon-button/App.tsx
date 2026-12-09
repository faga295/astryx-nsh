import { mount, signal, View } from "nsh";
import { Icon, IconButton, Text } from "astryx-nsh";

function App() {
  const opened = signal(false);
  return (
    <View class="gap-3 p-6">
      <IconButton
        label="Settings"
        icon={<Icon icon="wrench" color="inherit" />}
        onClick={() => opened.set(true)}
      />
      {opened() && (
        <Text type="supporting" color="secondary">
          Settings opened
        </Text>
      )}
    </View>
  );
}

mount(App);
