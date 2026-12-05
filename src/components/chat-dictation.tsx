import { cleanup, signal, type JSX } from "nsh";
import {
  ChatDictationButton as NativeChatDictationButton,
  type ChatDictationSize,
} from "astryx-nsh/native";

export type { ChatDictationSize };

export interface UseSpeechRecognitionOptions {
  lang?: string;
  continuous?: boolean;
  interimResults?: boolean;
  transformTranscript?: (transcript: string) => string;
  onTranscript?: (transcript: string, isFinal: boolean) => void;
  onResult?: (transcript: string) => void;
  onError?: (error: { error: string; message?: string }) => void;
  onStart?: () => void;
  onEnd?: () => void;
}

export interface UseSpeechRecognitionReturn {
  readonly isSupported: boolean;
  readonly isListening: boolean;
  readonly isSpeaking: boolean;
  readonly volume: number;
  readonly bands: number[];
  readonly rawBands: number[];
  readonly interimTranscript: string;
  start: () => void;
  stop: () => void;
  abort: () => void;
  toggle: () => void;
}

export interface ChatDictationInputHandle {
  focus?: () => void;
  insertText?: (text: string) => void;
}

export interface UseChatDictationOptions extends UseSpeechRecognitionOptions {
  hasSounds?: boolean;
  audioContext?: unknown;
  inputRef?: { current: ChatDictationInputHandle | null };
}

export type UseChatDictationReturn = UseSpeechRecognitionReturn;

export interface ChatDictationButtonProps {
  dictation: UseSpeechRecognitionReturn;
  size?: ChatDictationSize;
  isHiddenWhenUnsupported?: boolean;
  label?: string;
}

interface SpeechRecognitionAlternativeLike {
  transcript?: string;
}

interface SpeechRecognitionResultLike {
  isFinal?: boolean;
  0?: SpeechRecognitionAlternativeLike;
}

interface SpeechRecognitionEventLike {
  resultIndex?: number;
  results?: ArrayLike<SpeechRecognitionResultLike>;
}

interface SpeechRecognitionErrorEventLike {
  error?: string;
  message?: string;
}

interface SpeechRecognitionInstanceLike {
  lang: string;
  continuous: boolean;
  interimResults: boolean;
  onstart: (() => void) | null;
  onend: (() => void) | null;
  onspeechstart: (() => void) | null;
  onspeechend: (() => void) | null;
  onresult: ((event: SpeechRecognitionEventLike) => void) | null;
  onerror: ((event: SpeechRecognitionErrorEventLike) => void) | null;
  start: () => void;
  stop: () => void;
  abort: () => void;
}

type SpeechRecognitionCtor = new () => SpeechRecognitionInstanceLike;

function getSpeechRecognitionCtor(): SpeechRecognitionCtor | null {
  const g = globalThis as Record<string, unknown>;
  const ctor = g.SpeechRecognition ?? g.webkitSpeechRecognition;
  return typeof ctor === "function" ? (ctor as SpeechRecognitionCtor) : null;
}

const ZERO_BANDS = [0, 0, 0, 0, 0];

/**
 * Speech recognition hook that bridges Web SpeechRecognition when present
 * and degrades safely to `isSupported: false` with no-op controls on native/headless runtimes.
 */
export function useSpeechRecognition(
  options: UseSpeechRecognitionOptions = {},
): UseSpeechRecognitionReturn {
  const ctor = getSpeechRecognitionCtor();
  const isSupported = ctor !== null;
  const isListening = signal(false);
  const isSpeaking = signal(false);
  const volume = signal(0);
  const bands = signal<number[]>(ZERO_BANDS);
  const rawBands = signal<number[]>(ZERO_BANDS);
  const interimTranscript = signal("");

  let recognition: SpeechRecognitionInstanceLike | null = null;

  const stop = () => {
    if (!recognition) return;
    try {
      recognition.stop();
    } catch {
      // Ignore invalid state errors from stopped instances.
    }
  };

  const abort = () => {
    if (!recognition) {
      isListening.set(false);
      isSpeaking.set(false);
      interimTranscript.set("");
      return;
    }
    try {
      recognition.abort();
    } catch {
      // Ignore invalid state errors from stopped instances.
    }
    recognition = null;
    isListening.set(false);
    isSpeaking.set(false);
    interimTranscript.set("");
  };

  const start = () => {
    if (!ctor || isListening()) return;
    const instance = new ctor();
    if (options.lang) {
      instance.lang = options.lang;
    }
    instance.continuous = options.continuous ?? true;
    instance.interimResults = options.interimResults ?? true;
    instance.onstart = () => {
      isListening.set(true);
      options.onStart?.();
    };
    instance.onspeechstart = () => {
      isSpeaking.set(true);
    };
    instance.onspeechend = () => {
      isSpeaking.set(false);
    };
    instance.onresult = (event: SpeechRecognitionEventLike) => {
      const results = event.results;
      if (!results) return;
      const startIndex = event.resultIndex ?? 0;
      let interim = "";
      for (let i = startIndex; i < results.length; i++) {
        const entry = results[i];
        const raw = entry?.[0]?.transcript ?? "";
        const transformed = options.transformTranscript
          ? options.transformTranscript(raw)
          : raw;
        if (entry?.isFinal) {
          interimTranscript.set("");
          options.onTranscript?.(transformed, true);
          options.onResult?.(transformed);
        } else {
          interim += transformed;
        }
      }
      if (interim) {
        interimTranscript.set(interim);
        options.onTranscript?.(interim, false);
      }
    };
    instance.onerror = (event: SpeechRecognitionErrorEventLike) => {
      options.onError?.({
        error: event.error ?? "unknown",
        message: event.message,
      });
    };
    instance.onend = () => {
      isListening.set(false);
      isSpeaking.set(false);
      interimTranscript.set("");
      volume.set(0);
      bands.set(ZERO_BANDS);
      rawBands.set(ZERO_BANDS);
      recognition = null;
      options.onEnd?.();
    };
    recognition = instance;
    try {
      instance.start();
    } catch (err) {
      recognition = null;
      isListening.set(false);
      options.onError?.({
        error: "start-failed",
        message: err instanceof Error ? err.message : String(err),
      });
    }
  };

  const toggle = () => {
    if (isListening()) {
      stop();
    } else {
      start();
    }
  };

  try {
    cleanup(() => {
      abort();
    });
  } catch {
    // Allow calling outside a reactive owner (e.g. unit tests).
  }

  return {
    get isSupported() {
      return isSupported;
    },
    get isListening() {
      return isListening();
    },
    get isSpeaking() {
      return isSpeaking();
    },
    get volume() {
      return volume();
    },
    get bands() {
      return bands();
    },
    get rawBands() {
      return rawBands();
    },
    get interimTranscript() {
      return interimTranscript();
    },
    start,
    stop,
    abort,
    toggle,
  };
}

/**
 * Full dictation hook for ChatComposer, forwarding transformed transcripts
 * to `onTranscript`, `onResult`, and optional `inputRef.current.insertText`.
 */
export function useChatDictation(
  options: UseChatDictationOptions = {},
): UseChatDictationReturn {
  const { inputRef, onTranscript, onResult, ...speechOptions } = options;

  return useSpeechRecognition({
    ...speechOptions,
    onTranscript: (transcript, isFinal) => {
      if (inputRef?.current && isFinal) {
        inputRef.current.focus?.();
        inputRef.current.insertText?.(transcript + " ");
        onResult?.(transcript);
      }
      onTranscript?.(transcript, isFinal);
    },
    onResult: inputRef ? undefined : onResult,
  });
}

/**
 * Microphone toggle button wired to `useSpeechRecognition` or `useChatDictation`.
 */
export function ChatDictationButton(props: ChatDictationButtonProps): JSX.Element {
  return (
    <NativeChatDictationButton
      size={props.size}
      isHiddenWhenUnsupported={props.isHiddenWhenUnsupported}
      label={props.label}
      dictation={{
        isSupported: props.dictation.isSupported,
        isListening: props.dictation.isListening,
        isSpeaking: props.dictation.isSpeaking,
        volume: props.dictation.volume,
        bands: props.dictation.bands,
        rawBands: props.dictation.rawBands,
        interimTranscript: props.dictation.interimTranscript,
      }}
      onToggle={() => props.dictation.toggle()}
    />
  );
}
