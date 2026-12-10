import { colorScheme, mount, signal, View } from "nsh";
import {
  ChatComposer,
  ChatDictationButton,
  HStack,
  Text,
  VStack,
  type UseSpeechRecognitionReturn,
} from "astryx-nsh";

const IDLE_BANDS = [0, 0, 0, 0, 0];
const ACTIVE_BANDS = [0.06, 0.12, 0.16, 0.1, 0.05];

function App() {
  const listening = signal(false);

  const stop = () => listening.set(false);
  const start = () => listening.set(true);
  const toggle = () => listening.set(!listening());

  const dictation: UseSpeechRecognitionReturn = {
    get isSupported() {
      return true;
    },
    get isListening() {
      return listening();
    },
    get isSpeaking() {
      return listening();
    },
    get volume() {
      return listening() ? 0.14 : 0;
    },
    get bands() {
      return listening() ? ACTIVE_BANDS : IDLE_BANDS;
    },
    get rawBands() {
      return listening() ? ACTIVE_BANDS : IDLE_BANDS;
    },
    get interimTranscript() {
      return "";
    },
    start,
    stop,
    abort: stop,
    toggle,
  };

  return (
    <View class="p-6">
      <VStack gap={4} width={450} maxWidth="100%">
        <Text type="supporting" color="secondary">
          Click the microphone to start dictating. Speech is transcribed into
          the input.
        </Text>
        <ChatComposer
          onSubmit={() => {}}
          sendActions={<ChatDictationButton dictation={dictation} />}
        />
        {dictation.isListening && (
          <HStack gap={2} vAlign="center">
            <Text type="supporting" color="secondary">
              {dictation.isSpeaking ? "Speaking detected" : "Listening..."}
            </Text>
            <View
              class="overflow-hidden rounded-full"
              style={{
                width: 80,
                height: 6,
                backgroundColor:
                  colorScheme() === "dark" ? "#262626" : "#e5e5e5",
              }}
            >
              <View
                class="rounded-full"
                style={{
                  width: Math.round(80 * Math.min(dictation.volume * 2, 1)),
                  height: 6,
                  backgroundColor: dictation.isSpeaking
                    ? colorScheme() === "dark"
                      ? "#f1f1f1"
                      : "#1b1b1b"
                    : colorScheme() === "dark"
                      ? "#9e9e9e"
                      : "#474747",
                }}
              />
            </View>
          </HStack>
        )}
      </VStack>
    </View>
  );
}

mount(App);
