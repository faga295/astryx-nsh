import {mount, signal, Text, View} from "nsh";
import {Input} from "nsh/base";
import {BaseTypeahead, Button, createStaticSource, type BaseTypeaheadRef} from "astryx-nsh";
import {BaseTypeahead as SubpathBase} from "astryx-nsh/Typeahead";

const person = {id: "ada", label: "Ada"};
const source = createStaticSource([person]);

function App() {
  const readonly = signal(true);
  const inline = signal(true);
  const selected = signal("");
  let member: BaseTypeaheadRef | undefined;
  const focused = signal(false);
  return <View>
    <View onMouseEnter={() => inline.set(false)}><Text>Remove inline style</Text></View>
    <Input accessibilityLabel="Before member" />
    <SubpathBase aria-label="Member" value={null} searchSource={source} hasEntriesOnFocus debounceMs={0}
      ref={node => { member = node; }} onFocus={() => focused.set(true)} onBlur={() => focused.set(false)}
      isFocusableDisabled={readonly()} inputXStyle={{fontSize: 18, letterSpacing: 2}}
      xstyle={[{fontSize: 22}, {color: "#2468ac", width: 190}]}
      style={inline() ? {fontSize: 28, color: "#8a2040", width: 210} : undefined}
      onChange={item => selected.set(item?.label ?? "")} />
    <Button label="Toggle read-only" onClick={() => readonly.set(!readonly())} />
    <Button label="Focus member" onClick={() => member?.focus()} />
    <View style={{width: 300, flexDirection: "row"}}>
      <BaseTypeahead aria-label="Other member" value={null} searchSource={source}
        style={{flex: 1}} inputXStyle={{fontSize: 16}} onChange={() => {}} />
      <View style={{width: 80}} />
    </View>
    <Text>{"Chosen " + selected()}</Text><Text>{focused() ? "Member has focus" : "Focus outside"}</Text>
  </View>;
}
mount(App);
