import { mount, signal, Text, View } from "nsh";
import {
  Button,
  Field,
  InternationalizationProvider,
  useDirection,
  useLocale,
  useTranslator,
  type ProviderMessagesByLocale,
} from "astryx-nsh";

const locales = ["en-US", "zh-CN", "ar"] as const;

const messages: ProviderMessagesByLocale = {
  en: {
    greeting: "Welcome, {name}",
    summary: "Showing localized labels and writing direction.",
  },
  "zh-CN": {
    greeting: "欢迎，{name}",
    summary: "当前展示本地化文案与书写方向。",
  },
  ar: {
    greeting: "مرحبًا، {name}",
    summary: "عرض النصوص المترجمة واتجاه الكتابة.",
  },
};

function LocalePreview() {
  const t = useTranslator();
  return (
    <View class="gap-3">
      <Text>{`Locale: ${useLocale()} (${useDirection().toUpperCase()})`}</Text>
      <Text>{t("greeting", { name: "Astryx" })}</Text>
      <Field label="Notes" inputID="i18n-notes" isOptional>
        <Text>{t("summary")}</Text>
      </Field>
    </View>
  );
}

function App() {
  const locale = signal<(typeof locales)[number]>("en-US");

  return (
    <View class="gap-4 p-6">
      <View class="flex-row gap-2">
        {locales.map((code) => (
          <Button
            label={code}
            variant={locale() === code ? "primary" : "secondary"}
            onClick={() => locale.set(code)}
          />
        ))}
      </View>
      <InternationalizationProvider locale={locale()} messages={messages}>
        <LocalePreview />
      </InternationalizationProvider>
    </View>
  );
}

mount(App);
