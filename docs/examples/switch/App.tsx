import { mount, signal } from "nsh";
import { Switch } from "astryx-nsh";

function App() {
  const enabled = signal(false);
  return <Switch label="Sync changes" value={enabled()} onChange={next => enabled.set(next)} />;
}
mount(App);
