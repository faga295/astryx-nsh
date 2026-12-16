import { mount, signal, View } from "nsh";
import { ListInput, Text, type ListInputItem } from "astryx-nsh";

let nextId = 3;

function App() {
  const value = signal<ListInputItem[]>([
    { id: "guest-1", fields: ["Ada Lovelace", "ada@example.com"] },
    { id: "guest-2", fields: ["Grace Hopper", "grace@example.com"] },
  ]);
  const lastChange = signal("No changes yet");

  const reorderable = {
    onReorder: ({ key, to }: { key: string; to: number }) => {
      const current = value();
      const moved = current.find((item) => item.id === key);
      if (!moved) return;
      const rest = current.filter((item) => item.id !== key);
      rest.splice(to, 0, moved);
      value.set(rest);
      lastChange.set(`Moved ${key} to position ${to + 1}`);
    },
  };

  return (
    <View class="p-6">
      <View style={{ width: "100%", maxWidth: 620 }}>
        <ListInput
          label="Guests"
          description="Add the people who should receive an invitation."
          itemName="guest"
          value={value()}
          columns={[
            { key: "name", header: "Name" },
            { key: "email", header: "Email" },
          ]}
          maxItems={4}
          status={
            value().some((guest) => guest.fields[0]?.trim() === "")
              ? { type: "error", message: "Every guest needs a name." }
              : null
          }
          getItemStatus={(guest) =>
            guest.fields[0]?.trim() === ""
              ? { type: "error", message: "Name is required." }
              : null
          }
          onChange={(next, change) => {
            value.set(next);
            const label =
              change.type === "add"
                ? `Added ${change.item.id}`
                : change.type === "remove"
                  ? `Removed ${change.item.id}`
                  : `Updated ${change.item.id}.${change.columnKey ?? ""}`;
            lastChange.set(label);
          }}
          createItem={() => ({ id: `guest-${nextId++}`, fields: ["", ""] })}
          reorderable={reorderable}
        />
        <View class="mt-3">
          <Text type="supporting" color="secondary">
            {`Count: ${value().length} · ${lastChange()}`}
          </Text>
        </View>
      </View>
    </View>
  );
}

mount(App);
