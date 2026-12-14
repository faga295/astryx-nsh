import { computed, mount, signal, View } from "nsh";
import {
  Button,
  Card,
  Stack,
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHeader,
  TableHeaderCell,
  TableRow,
  Text,
} from "astryx-nsh";

interface LineItem {
  item: string;
  seats: number;
  amount: number;
}

const INITIAL_ITEMS: LineItem[] = [
  { item: "Core workspace", seats: 12, amount: 240 },
  { item: "CI build minutes", seats: 4, amount: 80 },
];

const EXTRA_ITEM: LineItem = {
  item: "Audit log retention",
  seats: 1,
  amount: 60,
};

function App() {
  const items = signal<LineItem[]>(INITIAL_ITEMS);
  const totalSeats = computed(() =>
    items().reduce((sum, row) => sum + row.seats, 0),
  );
  const totalAmount = computed(() =>
    items().reduce((sum, row) => sum + row.amount, 0),
  );

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <Stack direction="horizontal" gap={2}>
          <Button
            label="Add add-on"
            size="sm"
            variant="primary"
            isDisabled={items().length >= 3}
            onClick={() => items.set([...items(), EXTRA_ITEM])}
          />
          <Button
            label="Reset"
            size="sm"
            variant="secondary"
            isDisabled={items().length === INITIAL_ITEMS.length}
            onClick={() => items.set(INITIAL_ITEMS)}
          />
        </Stack>

        <Card width={560} maxWidth="100%">
          <Table label="Monthly invoice" dividers="rows">
            <TableHeader>
              <TableRow isHeaderRow>
                <TableHeaderCell>Item</TableHeaderCell>
                <TableHeaderCell>Units</TableHeaderCell>
                <TableHeaderCell>Monthly</TableHeaderCell>
              </TableRow>
            </TableHeader>
            <TableBody>
              {items().map((row) => (
                <TableRow>
                  <TableCell>{row.item}</TableCell>
                  <TableCell>{String(row.seats)}</TableCell>
                  <TableCell>{`$${row.amount}`}</TableCell>
                </TableRow>
              ))}
            </TableBody>
            <TableFooter>
              <TableRow isHeaderRow>
                <TableCell>{`Total (${items().length} items)`}</TableCell>
                <TableCell>{String(totalSeats())}</TableCell>
                <TableCell>
                  <Text weight="semibold">{`$${totalAmount()}`}</Text>
                </TableCell>
              </TableRow>
            </TableFooter>
          </Table>
        </Card>
      </Stack>
    </View>
  );
}

mount(App);
