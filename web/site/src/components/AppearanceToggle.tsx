import { Button } from "@base-ui/react/button";

interface Props {
  darkLabel: string;
  lightLabel: string;
}

export default function AppearanceToggle({ darkLabel, lightLabel }: Props) {
  function toggleAppearance() {
    const root = document.documentElement;
    const mode = root.dataset.mode === "dark" ? "light" : "dark";
    root.dataset.mode = mode;
    localStorage.setItem("appearance", mode);
    window.dispatchEvent(new Event("astryx-appearance-change"));
  }

  return (
    <Button className="appearance" onClick={toggleAppearance}>
      <span className="dark-label">{darkLabel}</span>
      <span className="light-label">{lightLabel}</span>
    </Button>
  );
}
