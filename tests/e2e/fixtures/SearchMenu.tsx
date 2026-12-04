import { mount, signal, Text, View } from "nsh";
import { Button, Typeahead, Tokenizer, TextInput, type BaseTypeaheadHandle,
  type BaseTypeaheadMenu, type TokenizerHandle } from "astryx-nsh";

const people = [{id: "ada", label: "Ada"}, {id: "lucy", label: "Lucy"}];
function App() {
  const single = {current: null as BaseTypeaheadHandle | null};
  const multi = {current: null as TokenizerHandle | null};
  const events = signal("");
  const query = signal("");
  const notes = signal("");
  const requests = signal(0);
  const asDialog = signal(true);
  const teamDialog = signal(true);
  const teamEvents = signal("");
  const source = {
    bootstrap: () => { requests.update(n => n + 1); return people; },
    search: () => { requests.update(n => n + 1); return people; },
  };
  const menu = (label: string): BaseTypeaheadMenu => ({
    role: "dialog", label,
    render: ({query, close}) => <View class="gap-2 p-2">
      <Text>{"Search text: " + query}</Text>
      <TextInput label="Notes" value={notes()} onChange={notes.set} />
      <Button label="Done" onClick={close} />
    </View>,
  });
  const personMenu = menu("Person actions");
  const teamMenu = menu("Team actions");
  return <View class="gap-3 p-3">
    <Typeahead label="Person" searchSource={source} handleRef={single} debounceMs={0}
      menu={asDialog() ? personMenu : {role: "listbox"}} value={null}
      onChange={item => {
        if (item) { asDialog.set(true); single.current?.open(); }
      }}
      onChangeQuery={query.set} onOpenChange={v => events.update(s => s + (v ? "+" : "-"))} />
    <Button label="Open person" onClick={() => single.current?.open()} />
    <Button label="Switch role" onClick={() => asDialog.update(v => !v)} />
    <Tokenizer label="Team" value={[]} searchSource={source} handleRef={multi} debounceMs={0}
      menu={teamDialog() ? teamMenu : {role: "listbox"}}
      onChange={() => { teamDialog.set(true); multi.current?.open(); }}
      onOpenChange={v => teamEvents.update(s => s + (v ? "+" : "-"))} />
    <Button label="Open team" onClick={() => multi.current?.open()} />
    <Button label="Switch team role" onClick={() => teamDialog.update(v => !v)} />
    <Text>{"Team events: " + teamEvents()}</Text>
    <Text>{"Open events: " + events()}</Text>
    <Text>{"Search requests: " + requests()}</Text>
    <Text>{"Typed: " + query()}</Text>
  </View>;
}
mount(App);
