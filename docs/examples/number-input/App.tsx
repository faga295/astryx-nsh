import {mount, signal} from "nsh";
import {NumberInput} from "astryx-nsh";
function App() {
  const value = signal<number | null>(2);
  return <NumberInput label="Copies" value={value()} onChange={next => value.set(next)} min={1} max={99} hasClear hasNumberSteppers isIntegerOnly />;
}
mount(App);
