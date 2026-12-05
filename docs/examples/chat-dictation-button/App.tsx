import { mount, signal, Text, View } from "nsh";
import {
  Button,
  ChatDictationButton,
  useSpeechRecognition,
  type ChatDictationSize,
  type UseSpeechRecognitionReturn,
} from "astryx-nsh";

const IDLE_BANDS = [0, 0, 0, 0, 0];
const NORMAL_BANDS = [0.06, 0.12, 0.16, 0.1, 0.05];
const LOUD_BANDS = [0.18, 0.24, 0.28, 0.2, 0.14];

function App() {
  const listening = signal(false);
  const loud = signal(false);
  const size = signal<ChatDictationSize>("md");
  const nativeSpeech = useSpeechRecognition();

  const stop = () => listening.set(false);
  const start = () => listening.set(true);
  const toggle = () => listening.set(!listening());

  const demoDictation: UseSpeechRecognitionReturn = {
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
      return listening() ? (loud() ? 0.28 : 0.14) : 0;
    },
    get bands() {
      return listening() ? (loud() ? LOUD_BANDS : NORMAL_BANDS) : IDLE_BANDS;
    },
    get rawBands() {
      return listening() ? (loud() ? LOUD_BANDS : NORMAL_BANDS) : IDLE_BANDS;
    },
    get interimTranscript() {
      return listening() ? "Draft release notes for v2" : "";
    },
    start,
    stop,
    abort: stop,
    toggle,
  };

  return (
    <View class="w-96 gap-4 p-6">
      <View class="flex-row items-center gap-3">
        <ChatDictationButton dictation={demoDictation} size={size()} />
        <Text>{listening() ? "Listening..." : "Click mic to start dictation"}</Text>
      </View>

      <View class="flex-row flex-wrap gap-2">
        <Button
          label={`Size: ${size()}`}
          size="sm"
          onClick={() => size.set(size() === "md" ? "sm" : "md")}
        />
        <Button
          label={loud() ? "Level: clipping" : "Level: normal"}
          size="sm"
          onClick={() => loud.set(!loud())}
        />
      </View>

      <View class="flex-row items-center gap-3 rounded-lg border border-neutral-300 p-3">
        <ChatDictationButton
          dictation={nativeSpeech}
          size={size()}
          isHiddenWhenUnsupported={false}
          label="Runtime speech recognition"
        />
        <Text>
          {nativeSpeech.isSupported
            ? "Runtime speech recognition available"
            : "Unsupported runtime (renders disabled when visible)"}
        </Text>
      </View>
    </View>
  );
}

mount(App);
