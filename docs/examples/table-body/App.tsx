import { computed, mount, signal, View } from "nsh";
import {
  Badge,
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
} from "astryx-nsh";

interface Job {
  name: string;
  schedule: string;
  status: "active" | "paused";
}

const JOBS: Job[] = [
  { name: "Daily billing sync", schedule: "02:00 UTC", status: "active" },
  { name: "Search index rebuild", schedule: "04:30 UTC", status: "active" },
  { name: "Archive old exports", schedule: "Sun 01:00 UTC", status: "paused" },
];

function App() {
  const filter = signal<"all" | "active" | "paused">("all");
  const visible = computed(() =>
    filter() === "all"
      ? JOBS
      : JOBS.filter((job) => job.status === filter()),
  );

  return (
    <View class="p-6">
      <Stack direction="vertical" gap={4}>
        <SegmentedControl
          label="Filter jobs"
          value={filter()}
          onChange={(next) => filter.set(next as "all" | "active" | "paused")}
        >
          <SegmentedControlItem value="all" label="All" />
          <SegmentedControlItem value="active" label="Active" />
          <SegmentedControlItem value="paused" label="Paused" />
        </SegmentedControl>

        <Card width={560} maxWidth="100%">
          <Table label="Scheduled jobs" hasHover>
            <TableHeader>
              <TableRow isHeaderRow>
                <TableHeaderCell>Job</TableHeaderCell>
                <TableHeaderCell>Schedule</TableHeaderCell>
                <TableHeaderCell>Status</TableHeaderCell>
              </TableRow>
            </TableHeader>
            <TableBody>
              {visible().map((job) => (
                <TableRow>
                  <TableCell>{job.name}</TableCell>
                  <TableCell>{job.schedule}</TableCell>
                  <TableCell>
                    <Badge
                      label={job.status === "active" ? "Active" : "Paused"}
                      variant={job.status === "active" ? "success" : "neutral"}
                    />
                  </TableCell>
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
