import { mount, View } from "nsh";
import { Link } from "astryx-nsh";

mount(() => (
  <View class="p-6">
    <Link href="#" isStandalone onClick={(event) => event.preventDefault()}>
      Documentation
    </Link>
  </View>
));
