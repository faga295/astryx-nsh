import { mount, signal, Text, View } from "nsh";
import {
  Button,
  CheckboxIndicator,
  CheckIndicator,
  RadioIndicator,
  type IndicatorSize,
  type IndicatorState,
} from "astryx-nsh";

function App() {
  const checkboxState = signal<IndicatorState<"multiSelection">>("checked");
  const radioState = signal<IndicatorState<"singleSelection">>("checked");
  const checkState = signal<IndicatorState<"singleSelection">>("checked");
  const size = signal<IndicatorSize>("md");
  const isDisabled = signal(false);

  const cycleCheckbox = () => {
    const current = checkboxState();
    checkboxState.set(
      current === "unchecked" ? "indeterminate" : current === "indeterminate" ? "checked" : "unchecked",
    );
  };

  return (
    <View class="w-80 gap-4 p-6">
      <View class="flex-row flex-wrap gap-2">
        <Button label="Cycle checkbox" size="sm" onClick={cycleCheckbox} />
        <Button
          label="Toggle radio"
          size="sm"
          onClick={() => radioState.set(radioState() === "checked" ? "unchecked" : "checked")}
        />
        <Button
          label="Toggle check"
          size="sm"
          onClick={() => checkState.set(checkState() === "checked" ? "unchecked" : "checked")}
        />
        <Button
          label={`Size: ${size()}`}
          size="sm"
          onClick={() => size.set(size() === "md" ? "sm" : "md")}
        />
        <Button
          label={isDisabled() ? "Enable" : "Disable"}
          size="sm"
          onClick={() => isDisabled.set(!isDisabled())}
        />
      </View>

      <View class="gap-3 rounded-lg border border-neutral-300 p-4">
        <View class="flex-row items-center gap-3">
          <CheckboxIndicator state={checkboxState()} size={size()} isDisabled={isDisabled()} />
          <Text>{`CheckboxIndicator (${checkboxState()})`}</Text>
        </View>
        <View class="flex-row items-center gap-3">
          <RadioIndicator state={radioState()} size={size()} isDisabled={isDisabled()} />
          <Text>{`RadioIndicator (${radioState()})`}</Text>
        </View>
        <View class="flex-row items-center gap-3">
          <View class="h-6 w-6 items-center justify-center">
            <CheckIndicator state={checkState()} size={size()} isDisabled={isDisabled()} />
          </View>
          <Text>{`CheckIndicator (${checkState()})`}</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
