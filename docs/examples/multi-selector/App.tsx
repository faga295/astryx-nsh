import { mount, signal } from "nsh";
import { MultiSelector } from "astryx-nsh";

function App() {
  const value = signal<string[]>(["Design"]);
  return <MultiSelector label="Teams" options={["Design", "Development", "Sales"]}
    value={value()} hasSearch hasSelectAll hasClear triggerDisplay="labels"
    onChange={next => value.set(next)} />;
}
mount(App);
