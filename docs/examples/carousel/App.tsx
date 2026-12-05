import { mount, Text, View } from "nsh";
import { Card, Carousel } from "astryx-nsh";

mount(() => <View class="w-96 p-6">
  <Carousel label="Featured templates" hasLoop>
    <Card class="w-40"><Text>Template 1</Text></Card>
    <Card class="w-40"><Text>Template 2</Text></Card>
    <Card class="w-40"><Text>Template 3</Text></Card>
    <Card class="w-40"><Text>Template 4</Text></Card>
  </Carousel>
</View>);
