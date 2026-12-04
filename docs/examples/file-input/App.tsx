import { mount, signal } from "nsh";
import { FileInput } from "astryx-nsh";

function App() {
  const files = signal<File | File[] | null>(null);
  return <FileInput label="Attach a report" accept=".txt,.pdf" value={files()} onChange={value => files.set(value)} />;
}
mount(App);
