import { mount, signal, View } from "nsh";
import {
  ChatComposer,
  ChatDictationButton,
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
      <VStack gap={2} width={450} maxWidth="100%">
        <ChatComposer
          placeholder="Type or dictate a message…"
          onSubmit={() => {}}
          sendActions={<ChatDictationButton dictation={dictation} />}
        />
        {listening() && (
          <Text type="supporting" color="secondary">
            Listening…
          </Text>
        )}
      </VStack>
    </View>
  );
}

mount(App);
