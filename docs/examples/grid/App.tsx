import { mount, View } from "nsh";
import { Card, Grid } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Grid columns={3} gap={2} width={400} maxWidth="100%">
      {Array.from({ length: 12 }, (_, i) => (
        <Card>{`Item ${i + 1}`}</Card>
      ))}
    </Grid>
  </View>
));
