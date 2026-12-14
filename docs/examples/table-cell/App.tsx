import { mount, signal, View } from "nsh";
import {
  Badge,
  Card,
  SegmentedControl,
  SegmentedControlItem,
  Stack,
  Table,
  TableBody,
  TableCell,
  TableFooter,
  TableHeader,
  TableHeaderCell,
  TableRow,
  Text,
  type TableVerticalAlign,
} from "astryx-nsh";

function App() {
  const verticalAlign = signal<TableVerticalAlign>("middle");

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <SegmentedControl
          label="Vertical alignment"
          value={verticalAlign()}
          onChange={(next) => verticalAlign.set(next as TableVerticalAlign)}
        >
          <SegmentedControlItem value="top" label="Top" />
          <SegmentedControlItem value="middle" label="Middle" />
          <SegmentedControlItem value="bottom" label="Bottom" />
        </SegmentedControl>

        <Card width={580} maxWidth="100%">
          <Table
            label="Plan comparison"
            dividers="grid"
            verticalAlign={verticalAlign()}
          >
            <TableHeader>
              <TableRow isHeaderRow>
                <TableHeaderCell>Component</TableHeaderCell>
                <TableHeaderCell>Notes</TableHeaderCell>
                <TableHeaderCell>Status</TableHeaderCell>
              </TableRow>
            </TableHeader>
            <TableBody>
              <TableRow>
                <TableCell>
                  <Stack direction="vertical" gap={0.5}>
                    <Text weight="semibold">Compute</Text>
                    <Text type="supporting" color="secondary">
                      4 vCPU, 16 GB RAM
                    </Text>
                  </Stack>
                </TableCell>
                <TableCell>Autoscaling enabled across 3 availability zones</TableCell>
                <TableCell>
                  <Badge label="Ready" variant="success" />
                </TableCell>
              </TableRow>
              <TableRow>
                <TableCell>
                  <Stack direction="vertical" gap={0.5}>
                    <Text weight="semibold">Storage</Text>
                    <Text type="supporting" color="secondary">
                      500 GB NVMe
                    </Text>
                  </Stack>
                </TableCell>
                <TableCell>Nightly encrypted snapshots retained for 30 days</TableCell>
                <TableCell>
                  <Badge label="Provisioning" variant="info" />
                </TableCell>
              </TableRow>
            </TableBody>
            <TableFooter>
              <TableRow>
                <TableCell colSpan={2}>
                  <Text type="supporting" color="secondary">
                    All regions inherit organization compliance defaults (colSpan=2)
                  </Text>
                </TableCell>
                <TableCell>
                  <Text weight="semibold">2 items</Text>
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
