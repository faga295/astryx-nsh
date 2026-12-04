import { mount, View } from "nsh";
import { Grid, Card, GridSpan } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Grid columns={{ minWidth: 80, max: 3 }} gap={2} rowHeight={36}>
    <Card>One</Card><Card>Two</Card>
    <GridSpan columns="full">Summary</GridSpan>
  </Grid>
</View>);
