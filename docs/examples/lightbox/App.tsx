import { mount, View } from "nsh";
import { Button, useLightbox } from "astryx-nsh";

function App() {
  const lightbox = useLightbox({
    hasZoom: true,
    media: [
      { src: "/icon.svg", alt: "Astryx mark", caption: "Astryx icon preview" },
      { src: "/icon.svg", alt: "Second slide", caption: "Gallery navigation" },
    ],
  });
  return <View class="gap-3 p-6">
    <Button label="Open lightbox" onClick={() => lightbox.open(0)} />
    {lightbox.element}
  </View>;
}

mount(App);
