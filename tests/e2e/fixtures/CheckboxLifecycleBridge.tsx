import { mount, signal, Text, View } from "nsh";
import { Button, CheckboxInput, type CheckboxValue } from "astryx-nsh";

function App() {
  const attempts = signal(0);
  const actions = signal(0);
  const retryValue = signal(false);
  const owner = signal<CheckboxValue>(false);
  const group = signal("Group ready");
  let started = 0;
  let finished = 0;
  const finishes: Array<() => void> = [];

  return (
    <View class="flex-1 gap-2 p-4">
      <CheckboxInput label="Throwing change" value={retryValue()}
        onChange={(checked) => {
          attempts.set(attempts() + 1);
          if (attempts() === 1) throw new Error("Expected onChange test throw");
          retryValue.set(checked);
        }}
        changeAction={() => actions.set(actions() + 1)} />
      <Text>{`Change attempts ${attempts()}; actions ${actions()}`}</Text>

      <CheckboxInput label="Changing owner" value={owner()}
        onChange={(checked) => owner.set(checked)}
        changeAction={(checked) => {
          const action = ++started;
          group.set(`Group started ${started}; requested ${checked}; finished ${finished}`);
          return new Promise<void>((resolve) => {
            finishes.push(() => {
              finished++;
              group.set(`Group started ${started}; finished ${finished}; last ${action}`);
              resolve();
            });
          });
        }} />
      <Button label="Set owner indeterminate" onClick={() => owner.set("indeterminate")} />
      <Button label="Finish newest group action" onClick={() => finishes.pop()?.()} />
      <Text>{`Owner value ${owner()}`}</Text>
      <Text>{group()}</Text>
    </View>
  );
}

mount(App);
