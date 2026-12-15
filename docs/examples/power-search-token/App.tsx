import { mount, signal, View } from "nsh";
import {
  PowerSearchToken,
  Text,
  type PowerSearchConfig,
  type PowerSearchField,
  type PowerSearchFilter,
  type PowerSearchOperator,
} from "astryx-nsh";

const operator: PowerSearchOperator = {
  key: "is",
  label: "is",
  value: { type: "string" },
};

const field: PowerSearchField = {
  key: "status",
  label: "Status",
  defaultOperator: "is",
  operators: [operator],
};

const config: PowerSearchConfig = {
  name: "TokenDemo",
  fields: [field],
};

const filter: PowerSearchFilter = {
  field: "status",
  operator: "is",
  value: { type: "string", value: "open" },
};

function App() {
  const status = signal("Ready");

  return (
    <View class="p-6">
      <View class="flex-row items-center gap-2">
        <PowerSearchToken
          config={config}
          filter={filter}
          field={field}
          operator={operator}
          maxLength={60}
          onClick={() => status.set("Activated")}
          onRemove={() => status.set("Removed")}
          isDisabled={false}
        />
        <View>
          <Text>{status()}</Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
