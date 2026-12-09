import { mount, View } from "nsh";
import { Link } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Link href="#" onClick={(event) => event.preventDefault()}>
      Learn more
    </Link>
  </View>
));
