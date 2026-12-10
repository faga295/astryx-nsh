import { mount, signal, View } from "nsh";
import { Icon, Stack, ToggleButton } from "astryx-nsh";

function App() {
  const isFavorited = signal(false);
  const isBookmarked = signal(true);
  const isMuted = signal(false);

  return (
    <View class="p-6">
      <Stack direction="horizontal" gap={3} vAlign="center">
        <ToggleButton
          label="Favorite"
          icon={<Icon icon="star" />}
          isPressed={isFavorited()}
          onPressedChange={(next) => isFavorited.set(next)}
          isIconOnly
        />
        <ToggleButton
          label="Bookmark"
          icon={<Icon icon="bookmark" />}
          isPressed={isBookmarked()}
          onPressedChange={(next) => isBookmarked.set(next)}
          isIconOnly
        />
        <ToggleButton
          label="Notifications"
          icon={<Icon icon="notification" />}
          isPressed={isMuted()}
          onPressedChange={(next) => isMuted.set(next)}
        >
          Notifications
        </ToggleButton>
      </Stack>
    </View>
  );
}

mount(App);
