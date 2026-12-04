import { keymap, mount, signal, Text, View } from "nsh";
import {
  Button,
  PowerSearch,
  TextInput,
  type PowerSearchConfig,
  type PowerSearchFilter,
  type PowerSearchPresentation,
} from "astryx-nsh";

const config: PowerSearchConfig = {
  name: "projects",
  fields: [
    {
      key: "window",
      label: "Window",
      operators: [{ key: "between", value: { type: "date_range" } }],
    },
    {
      key: "name",
      label: "Name",
      typeaheadAliases: ["project title"],
      operators: [
        { key: "contains", label: "contains", value: { type: "string" } },
      ],
    },
    {
      key: "star",
      label: "Starred",
      group: "Status",
      operators: [{ key: "yes", label: "is set", value: { type: "empty" } }],
    },
    {
      key: "size",
      label: "Size",
      operators: [
        { key: "eq", label: "equals", value: { type: "integer" } },
        { key: "gt", label: "above", value: { type: "integer" } },
        { key: "empty", label: "is empty", value: { type: "empty" } },
      ],
    },
    {
      key: "color",
      label: "Color",
      operators: [
        {
          key: "is",
          value: {
            type: "enum",
            values: [
              { value: "r", label: "Red" },
              { value: "b", label: "Blue" },
            ],
          },
        },
      ],
    },
    {
      key: "labels",
      label: "Labels",
      operators: [
        {
          key: "includes",
          value: {
            type: "enum_list",
            values: [
              { value: "x", label: "X" },
              { value: "y", label: "Y" },
            ],
          },
        },
      ],
    },
    {
      key: "tag",
      label: "Tag",
      operators: [{ key: "contains", value: { type: "string_list" } }],
    },
    {
      key: "due",
      label: "Due",
      typeaheadMinQueryLength: 4,
      operators: [{ key: "on", value: { type: "date_absolute" } }],
    },
    {
      key: "when",
      label: "When",
      operators: [{ key: "since", value: { type: "date_relative" } }],
    },
    {
      key: "owner",
      label: "Project owner",
      operators: [
        {
          key: "is",
          value: {
            type: "custom",
            Editor: (props) => (
              <View>
                <Text>{props.isDisabled ? "Custom editor locked" : "Custom editor editable"}</Text>
                <TextInput
                  label="Owner name"
                  value={props.value ?? ""}
                  isReadOnly={props.isDisabled}
                  onChange={(name) => props.onChange(name)}
                />
                <Button label="Set owner" onClick={() => props.onChange("Ada")} />
                <Text>{"Custom owner " + (props.value ?? "empty")}</Text>
              </View>
            ),
          },
        },
      ],
    },
  ],
};
const named = (value: string, locked = false): PowerSearchFilter => ({
  field: "name",
  operator: "contains",
  value: { type: "string", value },
  isReadOnly: locked,
});
const describe = (rows: PowerSearchFilter[]) =>
  rows
    .map((f) => (f.field === "name" ? String(f.value.value) : f.field))
    .join("/");
function App() {
  const filters = signal<PowerSearchFilter[]>([]);
  const events = signal<string[]>([]);
  const presentation = signal<PowerSearchPresentation>("bottom-sheet");
  const locked = signal(false);
  keymap.bind("ctrl+alt+l", () => locked.set(!locked()), { when: "always" });
  const currentConfig = signal<PowerSearchConfig>(config);
  const reset = (list: PowerSearchFilter[]) => {
    filters.set(list);
    events.set([]);
  };
  return (
    <View>
      <PowerSearch
        label="Projects"
        placeholder="Filter projects"
        config={currentConfig()}
        maxSearchResults={1}
        presentation={presentation()}
        isReadOnly={locked()}
        filters={filters()}
        onChange={(next, kind, index) => {
          events.update((list) => [
            ...list,
            kind + " " + index + " " + describe(next),
          ]);
          filters.set(next);
        }}
      />
      <Text>{locked() ? "Owner locked" : "Owner editable"}</Text>
      <Text>{"Configured fields: " + currentConfig().fields.length}</Text>
      <Text>{"Committed [" + describe(filters()) + "]"}</Text>
      <Text>{"Callbacks [" + events().join(" | ") + "]"}</Text>
      <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 4 }}>
        <Button
          label="Queue field removal"
          onClick={() =>
            setTimeout(
              () =>
                currentConfig.set({
                  ...config,
                  fields: config.fields.filter((field) => field.key !== "name"),
                }),
              2200,
            )
          }
        />
        <Button
          label="Restore fields"
          onClick={() => currentConfig.set(config)}
        />
        <Button
          label="Load unknown"
          onClick={() =>
            reset([
              {
                field: "unknown",
                operator: "op",
                value: { type: "string", value: "old" },
              },
            ])
          }
        />
        <Button
          label="Enable content search"
          onClick={() =>
            currentConfig.set({ ...config, contentSearchFieldKey: "name" })
          }
        />
        <Button
          label="Load filters"
          onClick={() =>
            reset([named("fixed", true), named("old"), named("gone")])
          }
        />
        <Button
          label="Queue owner update"
          onClick={() =>
            setTimeout(
              () =>
                filters.set([
                  named("external", true),
                  named("old"),
                  named("fixed", true),
                ]),
              1800,
            )
          }
        />
        <Button label="Empty filters" onClick={() => reset([])} />
        <Button
          label="Toggle read only"
          onClick={() => locked.set(!locked())}
        />
        <Button
          label="Use popover"
          onClick={() => presentation.set("popover")}
        />
        <Button
          label="Use adaptive"
          onClick={() => presentation.set("adaptive")}
        />
        <Button
          label="Use sheet"
          onClick={() => presentation.set("bottom-sheet")}
        />
      </View>
    </View>
  );
}
mount(App);
