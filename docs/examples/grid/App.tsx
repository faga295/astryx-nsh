import { mount, View } from "nsh";
import { Card, Grid } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Grid columns={3} gap={2}>
      <Card padding={4}>Item 1</Card>
      <Card padding={4}>Item 2</Card>
      <Card padding={4}>Item 3</Card>
    </Grid>
  </View>
));
