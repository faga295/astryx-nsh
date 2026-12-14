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
          pressedIcon={<Icon icon="star" color="accent" />}
          isPressed={isFavorited()}
          onPressedChange={(next) => isFavorited.set(next)}
          isIconOnly
        />
        <ToggleButton
          label="Bookmark"
          icon={<Icon icon="bookmark" />}
          pressedIcon={<Icon icon="bookmarkFilled" />}
          isPressed={isBookmarked()}
          onPressedChange={(next) => isBookmarked.set(next)}
          isIconOnly
        />
        <ToggleButton
          label="Notifications"
          icon={<Icon icon="notification" />}
          pressedIcon={<Icon icon="eyeSlash" />}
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
