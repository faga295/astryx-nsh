import { mount, View } from "nsh";
import { Card, Carousel } from "astryx-nsh";

mount(() => (
  <View class="w-96 p-6">
    <Carousel>
      <Card padding={4} width={160}>
        Slide 1
      </Card>
      <Card padding={4} width={160}>
        Slide 2
      </Card>
      <Card padding={4} width={160}>
        Slide 3
      </Card>
    </Carousel>
  </View>
));
