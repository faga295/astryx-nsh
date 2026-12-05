import {mount, signal, View} from "nsh";
import {Button, Drawer, DrawerHeader} from "astryx-nsh";
function App() {
  const open = signal(false);
  return <View><Button label="Open details" onClick={() => open.set(true)} />
    <Drawer label="Details" isOpen={open()} onOpenChange={next => open.set(next)}>
      <DrawerHeader title="Project details" onOpenChange={next => open.set(next)} />
    </Drawer></View>;
}
mount(App);
