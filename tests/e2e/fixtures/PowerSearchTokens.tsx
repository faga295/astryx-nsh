import { mount, signal, Text, View } from "nsh";
import {
  Button,
  PowerSearch,
  type PowerSearchConfig,
  type PowerSearchFilter,
  type PowerSearchPresentation,
  type PowerSearchTokenProps,
} from "astryx-nsh";

const config: PowerSearchConfig = {
  name: "projects",
  fields: [{
    key: "name", label: "Name",
    operators: [{ key: "contains", value: { type: "string" } }],
  }],
};

function ProjectToken(props: PowerSearchTokenProps) {
  if (props.config.name !== "projects" || props.field.key !== props.filter.field ||
      props.operator.key !== props.filter.operator || props.maxLength !== 28 ||
      props.timezoneID !== "UTC") {
    return <Text>Invalid token props</Text>;
  }
  const editable = typeof props.onClick === "function" && typeof props.onRemove === "function";
  const displayOnly = props.onClick === undefined && props.onRemove === undefined;
  const mode = props.isDisabled ? "Disabled" : displayOnly ? "Display" : editable ? "Editable" : "Invalid";
  return <Text>{mode + " " + props.filter.value.value}</Text>;
}

function App() {
  const presentation = signal<PowerSearchPresentation>("bottom-sheet");
  const disabled = signal(false);
  const readOnly = signal(false);
  const count = signal(0);
  const showAlternateAction = signal(false);
  const visits = signal(0);
  const departures = signal(0);
  const filters = signal<PowerSearchFilter[]>(["one", "two", "three"].map((value, i) => ({
    field: "name", operator: "contains", value: { type: "string", value }, isReadOnly: i === 0,
  })));
  return (
    <View>
      <PowerSearch
        label="Projects" config={config} filters={filters()} onChange={filters.set}
        presentation={presentation()} components={{ string: { Token: ProjectToken } }}
        onFocus={() => visits.set(visits() + 1)} onBlur={() => departures.set(departures() + 1)}
        placeholder="Filter projects" maxTokenLength={28} timezoneID="UTC"
        startIcon={<Text>Scope</Text>} status={{ type: "warning", message: "Check filters" }} statusVariant="tooltip"
        isDisabled={disabled()} isReadOnly={readOnly()} resultCount={count()}
        endContent={showAlternateAction()
          ? <Button label="Save a copy" onClick={() => count.set(count() + 10)} />
          : <Button label="Save view" onClick={() => count.set(count() + 1)} />}
      />
      <Text>{"Field visits " + visits() + " / " + departures()}</Text>
      <Button label="Switch presentation" onClick={() => presentation.set(presentation() === "popover" ? "bottom-sheet" : "popover")} />
      <Button label="Toggle disabled" onClick={() => disabled.set(!disabled())} />
      <Button label="Toggle read only" onClick={() => readOnly.set(!readOnly())} />
      <Button label="Change field action" onClick={() => showAlternateAction.set(!showAlternateAction())} />
    </View>
  );
}
mount(App);
