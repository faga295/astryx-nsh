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
  audioContext?: unknown;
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

interface VolumeAnalyser {
  calibrate: () => void;
  getVolume: () => number;
  getBands: (count: number) => number[];
  getRawBands: (count: number) => number[];
  cleanup: () => void;
}

interface AudioContextLike {
  state?: string;
  currentTime?: number;
  destination?: unknown;
  createMediaStreamSource?: (stream: unknown) => { connect: (node: unknown) => void; disconnect: () => void };
  createAnalyser?: () => {
    fftSize: number;
    smoothingTimeConstant: number;
    frequencyBinCount: number;
    getByteFrequencyData: (array: Uint8Array) => void;
  };
  createOscillator?: () => {
    type: string;
    frequency: {
      setValueAtTime: (v: number, t: number) => void;
      exponentialRampToValueAtTime: (v: number, t: number) => void;
    };
    connect: (node: unknown) => void;
    start: (t: number) => void;
    stop: (t: number) => void;
  };
  createGain?: () => {
    gain: {
      setValueAtTime: (v: number, t: number) => void;
      exponentialRampToValueAtTime: (v: number, t: number) => void;
    };
    connect: (node: unknown) => void;
  };
  resume?: () => Promise<void>;
  close?: () => Promise<void>;
}

let sharedAudioContext: AudioContextLike | null = null;

function getDefaultAudioContext(): AudioContextLike | null {
  const g = globalThis as Record<string, unknown>;
  const Ctor = (g.AudioContext ?? g.webkitAudioContext) as
    | (new () => AudioContextLike)
    | undefined;
  if (!Ctor) return null;
  if (!sharedAudioContext || sharedAudioContext.state === "closed") {
    sharedAudioContext = new Ctor();
  }
  if (sharedAudioContext.state === "suspended") {
    void sharedAudioContext.resume?.();
  }
  return sharedAudioContext;
}

async function createVolumeAnalyser(
  getCtx: () => AudioContextLike | null,
): Promise<VolumeAnalyser | null> {
  try {
    const globals = globalThis as unknown as {
      navigator?: {
        mediaDevices?: {
          getUserMedia?: (c: { audio: boolean }) => Promise<unknown>;
        };
      };
    };
    const stream = await globals.navigator?.mediaDevices?.getUserMedia?.({
      audio: true,
    });
    if (!stream) return null;
    const audioContext = getCtx();
    if (!audioContext?.createMediaStreamSource || !audioContext.createAnalyser) {
      return null;
    }
    const source = audioContext.createMediaStreamSource(stream);
    const analyser = audioContext.createAnalyser();
    analyser.fftSize = 256;
    analyser.smoothingTimeConstant = 0.5;
    source.connect(analyser);
    const dataArray = new Uint8Array(analyser.frequencyBinCount);
    const noiseFloor = new Float32Array(analyser.frequencyBinCount);
    let calibrationSamples = 0;
    const CALIBRATION_FRAMES = 60;

    function calibrate() {
      analyser.getByteFrequencyData(dataArray);
      calibrationSamples++;
      for (let i = 0; i < dataArray.length; i++) {
        const val = dataArray[i] / 255;
        if (val > noiseFloor[i]) noiseFloor[i] = val;
      }
    }

    function getCleanBin(i: number): number {
      const raw = dataArray[i] / 255;
      if (calibrationSamples < CALIBRATION_FRAMES) return 0;
      return Math.max(0, raw - noiseFloor[i] * 1.1);
    }

    const splits = (count: number) => {
      const voiceSplits = [3, 6, 11, 18, analyser.frequencyBinCount];
      return count <= voiceSplits.length ? voiceSplits.slice(0, count) : voiceSplits;
    };

    return {
      calibrate,
      getVolume: () => {
        analyser.getByteFrequencyData(dataArray);
        if (calibrationSamples < CALIBRATION_FRAMES) calibrate();
        let sum = 0;
        for (let i = 0; i < dataArray.length; i++) sum += getCleanBin(i);
        return sum / dataArray.length;
      },
      getBands: (count: number) => {
        analyser.getByteFrequencyData(dataArray);
        if (calibrationSamples < CALIBRATION_FRAMES) calibrate();
        const bands: number[] = [];
        let start = 1;
        for (const end of splits(count)) {
          let bandSum = 0;
          for (let i = start; i < end; i++) bandSum += getCleanBin(i);
          bands.push(bandSum / Math.max(1, end - start));
          start = end;
        }
        return bands;
      },
      getRawBands: (count: number) => {
        analyser.getByteFrequencyData(dataArray);
        const bands: number[] = [];
        let start = 1;
        for (const end of splits(count)) {
          let bandSum = 0;
          for (let i = start; i < end; i++) bandSum += dataArray[i] / 255;
          bands.push(bandSum / Math.max(1, end - start));
          start = end;
        }
        return bands;
      },
      cleanup: () => {
        try {
          source.disconnect();
        } catch {}
        const tracks = (stream as { getTracks?: () => Array<{ stop?: () => void }> }).getTracks?.();
        for (const track of tracks ?? []) track.stop?.();
      },
    };
  } catch {
    return null;
  }
}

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
  const getAudioContext = () =>
    (options.audioContext as AudioContextLike | undefined) ?? getDefaultAudioContext();
  let recognition: SpeechRecognitionInstanceLike | null = null;
  let analyser: VolumeAnalyser | null = null;
  let rafId: number | ReturnType<typeof setTimeout> | null = null;
  let cancelled = false;

  const schedule = (fn: () => void) => {
    const g = globalThis as {
      requestAnimationFrame?: (f: () => void) => number;
      setTimeout?: (f: () => void, ms: number) => ReturnType<typeof setTimeout>;
    };
    if (typeof g.requestAnimationFrame === "function") {
      return g.requestAnimationFrame(fn);
    }
    return setTimeout(fn, 16);
  };
  const unschedule = (handle: number | ReturnType<typeof setTimeout> | null) => {
    if (handle === null) return;
    const g = globalThis as {
      cancelAnimationFrame?: (h: number) => void;
      clearTimeout?: (h: ReturnType<typeof setTimeout>) => void;
    };
    if (typeof g.cancelAnimationFrame === "function") {
      g.cancelAnimationFrame(handle as number);
    } else {
      g.clearTimeout?.(handle as ReturnType<typeof setTimeout>);
    }
  };
  const poll = () => {
    if (cancelled) return;
    if (analyser) {
      volume.set(analyser.getVolume());
      bands.set(analyser.getBands(5));
      rawBands.set(analyser.getRawBands(5));
    }
    rafId = schedule(poll);
  };
  const startVolumePolling = () => {
    cancelled = false;
    void createVolumeAnalyser(getAudioContext).then((next) => {
      if (cancelled || !next) {
        next?.cleanup();
        return;
      }
      analyser?.cleanup();
      analyser = next;
      poll();
    });
  };
  const stopVolumePolling = () => {
    cancelled = true;
    unschedule(rafId);
    rafId = null;
    analyser?.cleanup();
    analyser = null;
    volume.set(0);
    bands.set(ZERO_BANDS);
    rawBands.set(ZERO_BANDS);
  };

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
      stopVolumePolling();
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
    stopVolumePolling();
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
      startVolumePolling();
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
      stopVolumePolling();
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
function playPlop(
  ctx: AudioContextLike | null,
  freq: number,
  delay: number,
  volume = 0.25,
) {
  try {
    if (!ctx?.createOscillator || !ctx.createGain || !ctx.destination) return;
    const now = ctx.currentTime ?? 0;
    const dur = freq < 200 ? 0.18 : 0.06;
    const osc = ctx.createOscillator();
    const gain = ctx.createGain();
    osc.type = "sine";
    osc.frequency.setValueAtTime(freq * 1.3, now + delay);
    osc.frequency.exponentialRampToValueAtTime(freq, now + delay + 0.01);
    osc.frequency.exponentialRampToValueAtTime(freq * 0.93, now + delay + dur);
    gain.gain.setValueAtTime(0.001, now);
    gain.gain.setValueAtTime(volume, now + delay);
    gain.gain.exponentialRampToValueAtTime(volume * 0.2, now + delay + dur * 0.12);
    gain.gain.exponentialRampToValueAtTime(0.001, now + delay + dur);
    osc.connect(gain);
    gain.connect(ctx.destination);
    osc.start(now + delay);
    osc.stop(now + delay + dur);
  } catch {
    // Best-effort audio cue.
  }
}

export function useChatDictation(
  options: UseChatDictationOptions = {},
): UseChatDictationReturn {
  const {
    inputRef,
    onTranscript,
    onResult,
    onStart,
    onEnd,
    hasSounds = false,
    audioContext,
    ...speechOptions
  } = options;
  const cueContext = () =>
    (audioContext as AudioContextLike | undefined) ?? getDefaultAudioContext();

  return useSpeechRecognition({
    ...speechOptions,
    audioContext,
    onStart: () => {
      if (hasSounds) {
        playPlop(cueContext(), 392, 0);
        playPlop(cueContext(), 523, 0.07);
      }
      onStart?.();
    },
    onEnd: () => {
      if (hasSounds) {
        playPlop(cueContext(), 523, 0);
        playPlop(cueContext(), 392, 0.07);
      }
      onEnd?.();
    },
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
