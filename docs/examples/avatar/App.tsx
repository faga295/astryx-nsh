import { mount, View } from "nsh";
import { Avatar, AvatarStatusDot, Stack } from "astryx-nsh";

const portrait = (bg: string, hair: string, skin: string, shirt: string) =>
  `data:image/svg+xml;utf8,${encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 160 128">` +
      `<rect width="160" height="128" fill="${bg}"/>` +
      `<circle cx="80" cy="48" r="24" fill="${hair}"/>` +
      `<circle cx="80" cy="52" r="20" fill="${skin}"/>` +
      `<path d="M36 128c4-28 22-42 44-42s40 14 44 42z" fill="${shirt}"/>` +
      `</svg>`,
  )}`;

const ANA_PHOTO = portrait("#e8eef7", "#3b2f2f", "#f2c6a0", "#2f5d8a");
const DREW_PHOTO = portrait("#f3ede6", "#5c4033", "#e6b48a", "#4a6b5d");
const JIHOO_PHOTO = portrait("#ece9f6", "#23232e", "#f5d0b5", "#5b4b8a");
const NAM_PHOTO = portrait("#e7f1ec", "#1f2428", "#dfb088", "#355c7d");

mount(() => (
  <View class="p-6">
    <Stack direction="horizontal" gap={4} vAlign="center" wrap="wrap">
      <Avatar
        src={ANA_PHOTO}
        name="Ana Thomas"
        size="xl"
        status={<AvatarStatusDot variant="success" label="Online" />}
      />
      <Avatar src={DREW_PHOTO} name="Drew Young" size="xl" />
      <Avatar src={JIHOO_PHOTO} name="Jihoo Song" size="xl" />
      <Avatar
        src={NAM_PHOTO}
        name="Nam Tran"
        size="xl"
        status={<AvatarStatusDot variant="error" label="Busy" />}
      />
    </Stack>
  </View>
));
