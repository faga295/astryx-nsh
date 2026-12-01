import { Text, View, mount, signal } from "nsh";
import { ChatComposer, ChatComposerDrawer } from "astryx-nsh";

function App() {
  const draft = signal("");
  const sent = signal("");
  const working = signal(false);
  return <View class="gap-3 p-4">
    <ChatComposer value={draft()} onChange={value => draft.set(value)}
      isDisabled={working()} isStopShown={working()} onStop={() => working.set(false)}
      onSubmit={value => { sent.set(value); working.set(true); }}
      drawer={<ChatComposerDrawer count={1} label="Attachments">README.md</ChatComposerDrawer>}
    />
    <Text>{working() ? "Responding to " + sent() : "Ready"}</Text>
  </View>;
}
mount(App);
