import {mount, signal} from "nsh";
import {ToggleButton} from "astryx-nsh";

function App() {
  const bold = signal(false);
  return <ToggleButton label="Bold" isPressed={bold()} onPressedChange={next => bold.set(next)} />;
}
mount(App);
