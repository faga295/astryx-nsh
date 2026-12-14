import { mount, signal, View } from "nsh";
import {
  Button,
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
  type TableDensity,
} from "astryx-nsh";

const RELEASES = [
  { version: "v2.4.0", channel: "Stable", owner: "Alice Johnson" },
  { version: "v2.5.0-rc.1", channel: "Canary", owner: "Bob Smith" },
  { version: "v2.3.4", channel: "LTS", owner: "Charlie Brown" },
];

function App() {
  const density = signal<TableDensity>("balanced");
  const hasHover = signal(true);

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <Stack direction="horizontal" gap={3} vAlign="center" wrap="wrap">
          <SegmentedControl
            label="Row density"
            value={density()}
            onChange={(next) => density.set(next as TableDensity)}
          >
            <SegmentedControlItem value="compact" label="Compact" />
            <SegmentedControlItem value="balanced" label="Balanced" />
            <SegmentedControlItem value="spacious" label="Spacious" />
          </SegmentedControl>

          <Button
            label={hasHover() ? "Hover: On" : "Hover: Off"}
            size="sm"
            variant="secondary"
            onClick={() => hasHover.set(!hasHover())}
          />
        </Stack>

        <Card width={560} maxWidth="100%">
          <Table label="Releases" density={density()} hasHover={hasHover()}>
            <TableHeader>
              <TableRow isHeaderRow>
                <TableHeaderCell>Version</TableHeaderCell>
                <TableHeaderCell>Channel</TableHeaderCell>
                <TableHeaderCell>Owner</TableHeaderCell>
              </TableRow>
            </TableHeader>
            <TableBody>
              {RELEASES.map((release) => (
                <TableRow>
                  <TableCell>{release.version}</TableCell>
                  <TableCell>{release.channel}</TableCell>
                  <TableCell>{release.owner}</TableCell>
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
