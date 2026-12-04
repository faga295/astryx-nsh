import { mount, View } from "nsh";
import { Card } from "astryx-nsh";

mount(() => <View class="gap-3 p-6">
  <Card variant="muted" padding={3}>Daily summary</Card>
  <Card elevation="low">Build complete</Card>
</View>);
