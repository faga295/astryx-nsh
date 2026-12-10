import { mount, signal, View } from "nsh";
import {
  Avatar,
  Center,
  Typeahead,
  TypeaheadItem,
  type SearchableItem,
  type SearchSource,
} from "astryx-nsh";

const people: SearchableItem[] = [
  { id: "1", label: "Alice Johnson", auxiliaryData: { role: "Engineer" } },
  { id: "2", label: "Bob Smith", auxiliaryData: { role: "Designer" } },
  {
    id: "3",
    label: "Charlie Brown",
    auxiliaryData: { role: "Product Manager" },
  },
  { id: "4", label: "Diana Prince", auxiliaryData: { role: "Data Scientist" } },
  { id: "5", label: "Eve Davis", auxiliaryData: { role: "QA Engineer" } },
];

const peopleSource: SearchSource = {
  search: (query) =>
    people.filter((p) => p.label.toLowerCase().includes(query.toLowerCase())),
  bootstrap: () => people.slice(0, 4),
};

function App() {
  const value = signal<SearchableItem | null>(null);

  return (
    <View class="p-6">
      <Center width={320}>
        <Typeahead
          label="Assignee"
          placeholder="Search people..."
          searchSource={peopleSource}
          value={value()}
          onChange={(next) => value.set(next)}
          renderItem={(item) => {
            const role = (item.auxiliaryData as { role?: string } | undefined)
              ?.role;
            return (
              <TypeaheadItem
                item={item}
                icon={<Avatar name={item.label} size="md" />}
                description={role}
              />
            );
          }}
        />
      </Center>
    </View>
  );
}

mount(App);
