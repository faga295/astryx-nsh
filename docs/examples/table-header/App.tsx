import { mount, signal, View } from "nsh";
import {
  Card,
  SegmentedControl,
  SegmentedControlItem,
  Stack,
  Table,
  TableBody,
  TableCell,
  TableHeader,
  TableHeaderCell,
  TableRow,
  type TableDividers,
} from "astryx-nsh";

const SERVICES = [
  { name: "auth-gateway", region: "us-west-2", uptime: "99.98%" },
  { name: "billing-worker", region: "us-east-1", uptime: "99.95%" },
  { name: "search-index", region: "eu-central-1", uptime: "99.99%" },
];

function App() {
  const dividers = signal<TableDividers>("rows");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <SegmentedControl
          label="Table dividers"
          value={dividers()}
          onChange={(next) => dividers.set(next as TableDividers)}
        >
          <SegmentedControlItem value="rows" label="Rows" />
          <SegmentedControlItem value="grid" label="Grid" />
          <SegmentedControlItem value="none" label="None" />
        </SegmentedControl>

        <Card width={560} maxWidth="100%">
          <Table label="Service status" dividers={dividers()} hasHover>
            <TableHeader>
              <TableRow isHeaderRow>
                <TableHeaderCell>Service</TableHeaderCell>
                <TableHeaderCell>Region</TableHeaderCell>
                <TableHeaderCell>Uptime</TableHeaderCell>
              </TableRow>
            </TableHeader>
            <TableBody>
              {SERVICES.map((service) => (
                <TableRow>
                  <TableCell>{service.name}</TableCell>
                  <TableCell>{service.region}</TableCell>
                  <TableCell>{service.uptime}</TableCell>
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
