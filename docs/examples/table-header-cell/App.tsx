import { computed, mount, signal, View } from "nsh";
import {
  Button,
  Card,
  Icon,
  SegmentedControl,
  SegmentedControlItem,
  Stack,
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableHeaderCell,
  TableRow,
  type TableDensity,
} from "astryx-nsh";

interface Endpoint {
  name: string;
  method: string;
  latencyMs: number;
}

const ENDPOINTS: Endpoint[] = [
  { name: "/v1/orders", method: "POST", latencyMs: 42 },
  { name: "/v1/catalog", method: "GET", latencyMs: 18 },
  { name: "/v1/sessions", method: "DELETE", latencyMs: 29 },
];

function App() {
  const density = signal<TableDensity>("balanced");
  const sortAsc = signal(true);

  const sorted = computed(() =>
    [...ENDPOINTS].sort((a, b) =>
      sortAsc() ? a.latencyMs - b.latencyMs : b.latencyMs - a.latencyMs,
    ),
  );

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <SegmentedControl
          label="Table density"
          value={density()}
          onChange={(next) => density.set(next as TableDensity)}
        >
          <SegmentedControlItem value="compact" label="Compact" />
          <SegmentedControlItem value="balanced" label="Balanced" />
          <SegmentedControlItem value="spacious" label="Spacious" />
        </SegmentedControl>

        <Card width={560} maxWidth="100%">
          <Table label="API latency" density={density()} dividers="grid">
            <TableHeader>
              <TableRow isHeaderRow>
                <TableHeaderCell>Endpoint</TableHeaderCell>
                <TableHeaderCell>Method</TableHeaderCell>
                <TableHeaderCell>
                  <Button
                    label={sortAsc() ? "Latency (asc)" : "Latency (desc)"}
                    variant="ghost"
                    size="sm"
                    icon={
                      <Icon
                        icon={sortAsc() ? "arrowUp" : "arrowDown"}
                        size="xsm"
                      />
                    }
                    onClick={() => sortAsc.set(!sortAsc())}
                  />
                </TableHeaderCell>
              </TableRow>
            </TableHeader>
            <TableBody>
              {sorted().map((row) => (
                <TableRow>
                  <TableCell>{row.name}</TableCell>
                  <TableCell>{row.method}</TableCell>
                  <TableCell>{`${row.latencyMs} ms`}</TableCell>
                </TableRow>
              ))}
            </TableBody>
          </Table>
        </Card>
      </Stack>
    </View>
  );
}

mount(App);
