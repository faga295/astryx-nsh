import { mount, View } from "nsh";
import { Button, useLightbox } from "astryx-nsh";

const sampleSlide =
  "data:image/svg+xml;utf8,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 320 200'%3E%3Crect width='320' height='200' rx='16' fill='%23f1f1f1'/%3E%3Crect x='24' y='24' width='272' height='152' rx='10' fill='%23ffffff' stroke='%23d4d4d4'/%3E%3Ccircle cx='160' cy='100' r='28' fill='%231b1b1b'/%3E%3C/svg%3E";

function App() {
  const lightbox = useLightbox({
    hasZoom: true,
    media: [
      { src: sampleSlide, alt: "Astryx mark", caption: "Astryx icon preview" },
      { src: sampleSlide, alt: "Second slide", caption: "Gallery navigation" },
    ],
  });
  return <View class="gap-3 p-6">
    <Button label="Open lightbox" onClick={() => lightbox.open(0)} />
    {lightbox.element}
  </View>;
}

mount(App);
