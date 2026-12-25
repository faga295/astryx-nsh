import { context, type JSX } from "nsh";
import {
  InternationalizationProvider as NativeInternationalizationProvider,
  type TextDirection,
} from "astryx-nsh/native";

export type { TextDirection };

export type Locale = string;

export type CalendarSystem =
  | "gregory"
  | "iso8601"
  | "buddhist"
  | "chinese"
  | "coptic"
  | "dangi"
  | "ethioaa"
  | "ethiopic"
  | "hebrew"
  | "indian"
  | "islamic-civil"
  | "islamic-tbla"
  | "islamic-umalqura"
  | "japanese"
  | "persian"
  | "roc";

export interface MessageEntry {
  defaultMessage: string;
  description?: string;
}

export type Catalog = Record<string, MessageEntry>;

export type RuntimeCatalog = Readonly<Record<string, string>>;

export type MessagesByLocale = Record<Locale, Catalog>;

export type ProviderMessagesByLocale = Record<Locale, Catalog | RuntimeCatalog>;

export type Overrides = Partial<Record<Locale, Record<string, string>>>;

export type TranslatorFn = (
  key: string,
  values?: Record<string, unknown>,
) => string;

export interface Translator {
  format(
    message: string,
    values?: Record<string, unknown>,
    locale?: string,
  ): string;
}

export interface InternationalizationContextValue {
  locale: Locale;
  direction: "ltr" | "rtl";
  calendar?: CalendarSystem;
  messages: MessagesByLocale;
  overrides?: Overrides;
  translate: TranslatorFn;
}

export interface InternationalizationProviderProps {
  locale: Locale;
  messages?: ProviderMessagesByLocale;
  overrides?: Overrides;
  dir?: "ltr" | "rtl";
  calendar?: CalendarSystem;
  children?: JSX.Element;
}

const RIGHT_TO_LEFT_SCRIPTS = new Set([
  "adlm", "arab", "armi", "avst", "chrs", "cprt", "elym", "gara", "hatr",
  "hebr", "hung", "khar", "lydi", "mand", "mani", "mend", "merc", "mero",
  "narb", "nbat", "nkoo", "orkh", "ougr", "palm", "phli", "phlp", "phnx",
  "prti", "rohg", "samr", "sarb", "sidt", "sogd", "sogo", "syrc", "thaa",
  "yezi",
]);

const RIGHT_TO_LEFT_LANGUAGES = new Set([
  "ar", "dv", "fa", "ha", "he", "iw", "khw", "ks", "ku", "ps", "sd", "syr",
  "ug", "ur", "yi",
]);

const DEFAULT_ENGLISH_FALLBACK: RuntimeCatalog = {
  "@astryx.alertDialog.cancel": "Cancel",
  "@astryx.dialog.close": "Close",
  "@astryx.pagination.next": "Next",
  "@astryx.pagination.previous": "Previous",
  "@astryx.pagination.page": "Page {page}",
  "@astryx.pagination.pageAnnounce": "Page {current}",
  "@astryx.common.loading": "Loading",
  "@astryx.selector.placeholder": "Select…",
  "@astryx.selector.searchPlaceholder": "Search…",
  "@astryx.selector.empty": "No options",
  "@astryx.selector.emptySearchResults": "No results found",
  "@astryx.selector.searchOptions": "Search options",
  "@astryx.selector.resultCount": "{count} results",
  "@astryx.selector.clearLabel": "Clear {label}",
  "@astryx.field.required": "Required",
  "@astryx.field.optional": "Optional",
  "@astryx.field.labelTooltip": "About {label}",
  "@astryx.inputClearButton.tooltip": "Clear",
  "@astryx.input.readOnly": "Read only",
  "@astryx.input.invalid": "Invalid value",
  "@astryx.spinner.loading": "Loading",
  "@astryx.chat.composer.placeholder": "Type a message…",
  "@astryx.chat.composerInput.label": "Message input",
  "@astryx.chatSendButton.send": "Send",
  "@astryx.chatSendButton.stop": "Stop",
  "@astryx.chatDictationButton.startDictation": "Start dictation",
  "@astryx.chatDictationButton.stopDictation": "Stop dictation",
  "@astryx.chatLayout.newMessages": "New messages",
  "@astryx.chatLayoutScrollButton.scrollToBottom": "Scroll to bottom",
  "@astryx.chatToolCalls.groupLabel": "{count} tool calls",
  "@astryx.chatToolCalls.status.pending": "Pending",
  "@astryx.chatToolCalls.status.running": "Running",
  "@astryx.chatToolCalls.status.complete": "Complete",
  "@astryx.chatToolCalls.status.error": "Failed",
  "@astryx.chatToolCalls.error": "Failed: {message}",
  "@astryx.chat.status.sending": "Sending",
  "@astryx.chat.status.sent": "Sent",
  "@astryx.chat.status.delivered": "Delivered",
  "@astryx.chat.status.read": "Read",
  "@astryx.chat.status.failed": "Failed",
  "@astryx.chat.messageFrom": "Message from {sender}",
  "@astryx.chat.messageAriaLabel": "Message {status}",
  "@astryx.chat.composerDrawer.label": "Items",
  "@astryx.chatComposerDrawer.expand": "Expand {label}",
  "@astryx.chatComposerDrawer.collapse": "Collapse {label}",
  "@astryx.chatTriggerMenu.searching": "Loading…",
  "@astryx.chatTriggerMenu.noResults": "No results",
  "@astryx.chatTriggerMenu.suggestions": "Suggestions",
  "@astryx.dateInput.placeholder": "Select a date",
  "@astryx.dateInput.openCalendar": "Open calendar",
  "@astryx.dateInput.closeCalendar": "Close calendar",
  "@astryx.dateInput.chooseDate": "Choose date",
  "@astryx.dateInput.invalidDate": "Invalid date",
  "@astryx.calendar.previousMonth": "Previous month",
  "@astryx.calendar.nextMonth": "Next month",
  "@astryx.common.close": "Close",
  "@astryx.common.cancel": "Cancel",
  "@astryx.common.confirm": "Confirm",
  "@astryx.chart.bottomAxisTitle": "Bottom axis: {title}",
  "@astryx.chart.leftAxisTitle": "Left axis: {title}",
  "@astryx.codeDiff.added": "Added",
  "@astryx.codeDiff.addedCount": "+{count, number}",
  "@astryx.codeDiff.binary": "Binary file not shown",
  "@astryx.codeDiff.columnChange": "Change",
  "@astryx.codeDiff.columnCode": "Code",
  "@astryx.codeDiff.columnNewCode": "Changed code",
  "@astryx.codeDiff.columnNewLine": "Changed line number",
  "@astryx.codeDiff.columnOldCode": "Original code",
  "@astryx.codeDiff.columnOldLine": "Original line number",
  "@astryx.codeDiff.hideFullDiff": "Hide full diff",
  "@astryx.codeDiff.label": "Diff",
  "@astryx.codeDiff.largeChange":
    "Large change: {count, plural, one {# line} other {# lines}}",
  "@astryx.codeDiff.lineNumberButton":
    "{side, select, old {Original line {line, number}} other {Changed line {line, number}}}",
  "@astryx.codeDiff.noChanges": "No content changes",
  "@astryx.codeDiff.removed": "Removed",
  "@astryx.codeDiff.removedCount": "−{count, number}",
  "@astryx.codeDiff.renamedPath": "{oldPath} → {newPath}",
  "@astryx.codeDiff.showFullDiff": "Show full diff",
  "@astryx.codeDiff.stats":
    "{added, plural, one {# line added} other {# lines added}}, {removed, plural, one {# line removed} other {# lines removed}}",
  "@astryx.codeDiff.statusAdded": "Added",
  "@astryx.codeDiff.statusDeleted": "Deleted",
  "@astryx.codeDiff.statusRenamed": "Renamed",
  "@astryx.kbd.key.down": "Down arrow",
  "@astryx.kbd.key.left": "Left arrow",
  "@astryx.kbd.key.right": "Right arrow",
  "@astryx.kbd.key.up": "Up arrow",
  "@astryx.keyboardHint.toNavigate": "to navigate",
  "@astryx.list.reorderHintKeyboard":
    "Press Space or Enter, then the arrow keys to move this item one place at a time. Press Escape when you are done.",
  "@astryx.list.reorderNotMoved": "Can't move {label}",
  "@astryx.richTextEditor.linkPopover.edit": "Edit link",
  "@astryx.richTextEditor.linkPopover.label": "Link",
  "@astryx.richTextEditor.linkPopover.openInNewTab": "Open in new tab",
  "@astryx.richTextEditor.selectionToolbar.label": "Selected text",
};

const FR_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "Sélectionner…",
  "@astryx.selector.searchPlaceholder": "Rechercher…",
  "@astryx.selector.empty": "Aucune option",
  "@astryx.selector.emptySearchResults": "Aucun résultat trouvé",
  "@astryx.selector.searchOptions": "Rechercher des options",
  "@astryx.selector.resultCount": "{count} résultats",
  "@astryx.selector.clearLabel": "Effacer {label}",
  "@astryx.field.required": "Obligatoire",
  "@astryx.field.optional": "Facultatif",
  "@astryx.field.labelTooltip": "À propos de {label}",
  "@astryx.inputClearButton.tooltip": "Effacer",
  "@astryx.input.readOnly": "Lecture seule",
  "@astryx.input.invalid": "Valeur invalide",
  "@astryx.spinner.loading": "Chargement",
  "@astryx.chat.composer.placeholder": "Écrivez un message…",
  "@astryx.chat.composerInput.label": "Saisie du message",
  "@astryx.chatSendButton.send": "Envoyer",
  "@astryx.chatSendButton.stop": "Arrêter",
  "@astryx.chatDictationButton.startDictation": "Démarrer la dictée",
  "@astryx.chatDictationButton.stopDictation": "Arrêter la dictée",
  "@astryx.chatLayout.newMessages": "Nouveaux messages",
  "@astryx.chatLayoutScrollButton.scrollToBottom": "Défiler vers le bas",
  "@astryx.chatToolCalls.groupLabel": "{count} appels d’outils",
  "@astryx.chatToolCalls.status.pending": "En attente",
  "@astryx.chatToolCalls.status.running": "En cours",
  "@astryx.chatToolCalls.status.complete": "Terminé",
  "@astryx.chatToolCalls.status.error": "Échec",
  "@astryx.chatToolCalls.error": "Échec : {message}",
  "@astryx.chat.status.sending": "Envoi…",
  "@astryx.chat.status.sent": "Envoyé",
  "@astryx.chat.status.delivered": "Distribué",
  "@astryx.chat.status.read": "Lu",
  "@astryx.chat.status.failed": "Échec",
  "@astryx.chat.messageFrom": "Message de {sender}",
  "@astryx.chat.messageAriaLabel": "Message {status}",
  "@astryx.chat.composerDrawer.label": "Éléments",
  "@astryx.chatComposerDrawer.expand": "Développer {label}",
  "@astryx.chatComposerDrawer.collapse": "Réduire {label}",
  "@astryx.chatTriggerMenu.searching": "Chargement…",
  "@astryx.chatTriggerMenu.noResults": "Aucun résultat",
  "@astryx.chatTriggerMenu.suggestions": "Suggestions",
  "@astryx.dateInput.placeholder": "Sélectionner une date",
  "@astryx.dateInput.openCalendar": "Ouvrir le calendrier",
  "@astryx.dateInput.closeCalendar": "Fermer le calendrier",
  "@astryx.dateInput.chooseDate": "Choisir une date",
  "@astryx.dateInput.invalidDate": "Date invalide",
  "@astryx.calendar.previousMonth": "Mois précédent",
  "@astryx.calendar.nextMonth": "Mois suivant",
  "@astryx.dialog.close": "Fermer",
  "@astryx.alertDialog.cancel": "Annuler",
  "@astryx.common.close": "Fermer",
  "@astryx.common.cancel": "Annuler",
  "@astryx.common.confirm": "Confirmer",
};

const ES_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "Seleccionar…",
  "@astryx.selector.searchPlaceholder": "Buscar…",
  "@astryx.selector.empty": "Sin opciones",
  "@astryx.selector.emptySearchResults": "No se encontraron resultados",
  "@astryx.field.required": "Obligatorio",
  "@astryx.field.optional": "Opcional",
  "@astryx.inputClearButton.tooltip": "Borrar",
  "@astryx.input.readOnly": "Solo lectura",
  "@astryx.spinner.loading": "Cargando",
  "@astryx.chatSendButton.send": "Enviar",
  "@astryx.chatSendButton.stop": "Detener",
  "@astryx.common.close": "Cerrar",
  "@astryx.common.cancel": "Cancelar",
  "@astryx.common.confirm": "Confirmar",
};

const DE_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "Auswählen…",
  "@astryx.selector.searchPlaceholder": "Suchen…",
  "@astryx.selector.empty": "Keine Optionen",
  "@astryx.selector.emptySearchResults": "Keine Ergebnisse gefunden",
  "@astryx.field.required": "Erforderlich",
  "@astryx.field.optional": "Optional",
  "@astryx.inputClearButton.tooltip": "Leeren",
  "@astryx.input.readOnly": "Nur lesen",
  "@astryx.spinner.loading": "Wird geladen",
  "@astryx.chatSendButton.send": "Senden",
  "@astryx.chatSendButton.stop": "Stopp",
  "@astryx.common.close": "Schließen",
  "@astryx.common.cancel": "Abbrechen",
  "@astryx.common.confirm": "Bestätigen",
};

const JA_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "選択…",
  "@astryx.selector.searchPlaceholder": "検索…",
  "@astryx.selector.empty": "オプションなし",
  "@astryx.selector.emptySearchResults": "結果が見つかりません",
  "@astryx.field.required": "必須",
  "@astryx.field.optional": "任意",
  "@astryx.inputClearButton.tooltip": "クリア",
  "@astryx.input.readOnly": "読み取り専用",
  "@astryx.spinner.loading": "読み込み中",
  "@astryx.chatSendButton.send": "送信",
  "@astryx.chatSendButton.stop": "停止",
  "@astryx.common.close": "閉じる",
  "@astryx.common.cancel": "キャンセル",
  "@astryx.common.confirm": "確認",
};

const KO_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "선택…",
  "@astryx.selector.searchPlaceholder": "검색…",
  "@astryx.selector.empty": "옵션 없음",
  "@astryx.selector.emptySearchResults": "결과를 찾을 수 없음",
  "@astryx.field.required": "필수",
  "@astryx.field.optional": "선택 사항",
  "@astryx.inputClearButton.tooltip": "지우기",
  "@astryx.input.readOnly": "읽기 전용",
  "@astryx.spinner.loading": "불러오는 중",
  "@astryx.chatSendButton.send": "보내기",
  "@astryx.chatSendButton.stop": "중지",
  "@astryx.common.close": "닫기",
  "@astryx.common.cancel": "취소",
  "@astryx.common.confirm": "확인",
};

const PT_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "Selecionar…",
  "@astryx.selector.searchPlaceholder": "Pesquisar…",
  "@astryx.selector.empty": "Nenhuma opção",
  "@astryx.selector.emptySearchResults": "Nenhum resultado encontrado",
  "@astryx.field.required": "Obrigatório",
  "@astryx.field.optional": "Opcional",
  "@astryx.inputClearButton.tooltip": "Limpar",
  "@astryx.input.readOnly": "Somente leitura",
  "@astryx.spinner.loading": "Carregando",
  "@astryx.chatSendButton.send": "Enviar",
  "@astryx.chatSendButton.stop": "Parar",
  "@astryx.common.close": "Fechar",
  "@astryx.common.cancel": "Cancelar",
  "@astryx.common.confirm": "Confirmar",
};

const AR_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "اختر…",
  "@astryx.selector.searchPlaceholder": "بحث…",
  "@astryx.selector.empty": "لا توجد خيارات",
  "@astryx.selector.emptySearchResults": "لا توجد نتائج",
  "@astryx.field.required": "مطلوب",
  "@astryx.field.optional": "اختياري",
  "@astryx.inputClearButton.tooltip": "مسح",
  "@astryx.input.readOnly": "للقراءة فقط",
  "@astryx.spinner.loading": "جارٍ التحميل",
  "@astryx.chatSendButton.send": "إرسال",
  "@astryx.chatSendButton.stop": "إيقاف",
  "@astryx.common.close": "إغلاق",
  "@astryx.common.cancel": "إلغاء",
  "@astryx.common.confirm": "تأكيد",
};

const ZH_CATALOG: RuntimeCatalog = {
  ...DEFAULT_ENGLISH_FALLBACK,
  "@astryx.selector.placeholder": "请选择…",
  "@astryx.selector.searchPlaceholder": "搜索…",
  "@astryx.selector.empty": "没有选项",
  "@astryx.selector.emptySearchResults": "无搜索结果",
  "@astryx.selector.searchOptions": "搜索选项",
  "@astryx.selector.resultCount": "{count} 条结果",
  "@astryx.selector.clearLabel": "清除 {label}",
  "@astryx.field.required": "必填",
  "@astryx.field.optional": "可选",
  "@astryx.field.labelTooltip": "关于 {label}",
  "@astryx.inputClearButton.tooltip": "清除",
  "@astryx.input.readOnly": "只读",
  "@astryx.input.invalid": "值无效",
  "@astryx.spinner.loading": "加载中",
  "@astryx.chat.composer.placeholder": "输入消息…",
  "@astryx.chat.composerInput.label": "消息输入框",
  "@astryx.chatSendButton.send": "发送",
  "@astryx.chatSendButton.stop": "停止",
  "@astryx.chatDictationButton.startDictation": "开始语音输入",
  "@astryx.chatDictationButton.stopDictation": "停止语音输入",
  "@astryx.chatLayout.newMessages": "新消息",
  "@astryx.chatLayoutScrollButton.scrollToBottom": "滚动到底部",
  "@astryx.chatToolCalls.groupLabel": "{count} 次工具调用",
  "@astryx.chatToolCalls.status.pending": "等待中",
  "@astryx.chatToolCalls.status.running": "运行中",
  "@astryx.chatToolCalls.status.complete": "已完成",
  "@astryx.chatToolCalls.status.error": "失败",
  "@astryx.chatToolCalls.error": "失败：{message}",
  "@astryx.chat.status.sending": "发送中",
  "@astryx.chat.status.sent": "已发送",
  "@astryx.chat.status.delivered": "已送达",
  "@astryx.chat.status.read": "已读",
  "@astryx.chat.status.failed": "发送失败",
  "@astryx.chat.messageFrom": "来自 {sender} 的消息",
  "@astryx.chat.messageAriaLabel": "消息{status}",
  "@astryx.chat.composerDrawer.label": "项目",
  "@astryx.chatComposerDrawer.expand": "展开 {label}",
  "@astryx.chatComposerDrawer.collapse": "收起 {label}",
  "@astryx.chatTriggerMenu.searching": "加载中…",
  "@astryx.chatTriggerMenu.noResults": "无结果",
  "@astryx.chatTriggerMenu.suggestions": "建议",
  "@astryx.dateInput.placeholder": "选择日期",
  "@astryx.dateInput.openCalendar": "打开日历",
  "@astryx.dateInput.closeCalendar": "关闭日历",
  "@astryx.dateInput.chooseDate": "选择日期",
  "@astryx.dateInput.invalidDate": "日期无效",
  "@astryx.calendar.previousMonth": "上个月",
  "@astryx.calendar.nextMonth": "下个月",
  "@astryx.dialog.close": "关闭",
  "@astryx.alertDialog.cancel": "取消",
  "@astryx.common.close": "关闭",
  "@astryx.common.cancel": "取消",
  "@astryx.common.confirm": "确认",
  "@astryx.chart.bottomAxisTitle": "底部坐标轴：{title}",
  "@astryx.chart.leftAxisTitle": "左侧坐标轴：{title}",
  "@astryx.codeDiff.added": "已添加",
  "@astryx.codeDiff.addedCount": "+{count, number}",
  "@astryx.codeDiff.binary": "不显示二进制文件",
  "@astryx.codeDiff.columnChange": "更改",
  "@astryx.codeDiff.columnCode": "代码",
  "@astryx.codeDiff.columnNewCode": "更改后的代码",
  "@astryx.codeDiff.columnNewLine": "更改后行号",
  "@astryx.codeDiff.columnOldCode": "原始代码",
  "@astryx.codeDiff.columnOldLine": "原始行号",
  "@astryx.codeDiff.hideFullDiff": "隐藏完整差异",
  "@astryx.codeDiff.label": "差异",
  "@astryx.codeDiff.largeChange":
    "大幅更改：{count, plural, other {# 行}}",
  "@astryx.codeDiff.lineNumberButton":
    "{side, select, old {原始第 {line, number} 行} other {更改后第 {line, number} 行}}",
  "@astryx.codeDiff.noChanges": "无内容更改",
  "@astryx.codeDiff.removed": "已删除",
  "@astryx.codeDiff.removedCount": "−{count, number}",
  "@astryx.codeDiff.renamedPath": "{oldPath} → {newPath}",
  "@astryx.codeDiff.showFullDiff": "显示完整差异",
  "@astryx.codeDiff.stats":
    "{added, plural, other {新增 # 行}}，{removed, plural, other {删除 # 行}}",
  "@astryx.codeDiff.statusAdded": "已添加",
  "@astryx.codeDiff.statusDeleted": "已删除",
  "@astryx.codeDiff.statusRenamed": "已重命名",
  "@astryx.kbd.key.down": "下箭头",
  "@astryx.kbd.key.left": "左箭头",
  "@astryx.kbd.key.right": "右箭头",
  "@astryx.kbd.key.up": "上箭头",
  "@astryx.keyboardHint.toNavigate": "进行导航",
  "@astryx.list.reorderHintKeyboard":
    "按空格键或 Enter 键，然后使用方向键一次移动一个位置。完成后按 Escape 键。",
  "@astryx.list.reorderNotMoved": "无法移动 {label}",
  "@astryx.richTextEditor.linkPopover.edit": "编辑链接",
  "@astryx.richTextEditor.linkPopover.label": "链接",
  "@astryx.richTextEditor.linkPopover.openInNewTab": "在新标签页中打开",
  "@astryx.richTextEditor.selectionToolbar.label": "所选文本",
};

/** Shipped locale catalogs available without a messages prop. */
export const shippedCatalogs: Readonly<Record<string, RuntimeCatalog>> = {
  en: DEFAULT_ENGLISH_FALLBACK,
  fr: FR_CATALOG,
  "fr-FR": FR_CATALOG,
  es: ES_CATALOG,
  "es-ES": ES_CATALOG,
  de: DE_CATALOG,
  "de-DE": DE_CATALOG,
  ja: JA_CATALOG,
  "ja-JP": JA_CATALOG,
  ko: KO_CATALOG,
  "ko-KR": KO_CATALOG,
  pt: PT_CATALOG,
  "pt-BR": PT_CATALOG,
  ar: AR_CATALOG,
  zh: ZH_CATALOG,
  "zh-CN": ZH_CATALOG,
};

export const frCatalog: RuntimeCatalog = FR_CATALOG;
export const frFR: RuntimeCatalog = FR_CATALOG;
export const fr: RuntimeCatalog = FR_CATALOG;
export const esCatalog: RuntimeCatalog = ES_CATALOG;
export const esES: RuntimeCatalog = ES_CATALOG;
export const es: RuntimeCatalog = ES_CATALOG;
export const deCatalog: RuntimeCatalog = DE_CATALOG;
export const deDE: RuntimeCatalog = DE_CATALOG;
export const de: RuntimeCatalog = DE_CATALOG;
export const jaCatalog: RuntimeCatalog = JA_CATALOG;
export const jaJP: RuntimeCatalog = JA_CATALOG;
export const ja: RuntimeCatalog = JA_CATALOG;
export const koCatalog: RuntimeCatalog = KO_CATALOG;
export const koKR: RuntimeCatalog = KO_CATALOG;
export const ko: RuntimeCatalog = KO_CATALOG;
export const ptCatalog: RuntimeCatalog = PT_CATALOG;
export const ptBR: RuntimeCatalog = PT_CATALOG;
export const pt: RuntimeCatalog = PT_CATALOG;
export const arCatalog: RuntimeCatalog = AR_CATALOG;
export const arSA: RuntimeCatalog = AR_CATALOG;
export const ar: RuntimeCatalog = AR_CATALOG;
export const zhCatalog: RuntimeCatalog = ZH_CATALOG;
export const zhCN: RuntimeCatalog = ZH_CATALOG;
export const zh: RuntimeCatalog = ZH_CATALOG;

/**
 * Determine the writing direction (`"ltr"` or `"rtl"`) for a BCP 47 locale tag.
 */
export function getLocaleDirection(locale: string): "ltr" | "rtl" {
  const trimmed = typeof locale === "string" ? locale.trim() : "";
  if (!trimmed) {
    return "ltr";
  }

  if (typeof Intl !== "undefined" && typeof Intl.Locale === "function") {
    try {
      const loc = new Intl.Locale(trimmed) as Intl.Locale & {
        getTextInfo?: () => { direction?: string };
        textInfo?: { direction?: string };
      };
      const direction = (loc.getTextInfo?.() ?? loc.textInfo)?.direction;
      if (direction === "rtl" || direction === "ltr") {
        return direction;
      }
      const maximized = loc.maximize();
      if (maximized.script) {
        return RIGHT_TO_LEFT_SCRIPTS.has(maximized.script.toLowerCase())
          ? "rtl"
          : "ltr";
      }
    } catch {}
  }

  const parts = trimmed.split(/[-_]/).filter(Boolean);
  if (parts.length === 0) {
    return "ltr";
  }
  for (let i = 1; i < parts.length; i++) {
    const part = parts[i];
    if (part.length === 4 && /^[a-zA-Z]{4}$/.test(part)) {
      return RIGHT_TO_LEFT_SCRIPTS.has(part.toLowerCase()) ? "rtl" : "ltr";
    }
  }
  return RIGHT_TO_LEFT_LANGUAGES.has(parts[0].toLowerCase()) ? "rtl" : "ltr";
}

function canonicalizeTag(locale: Locale): string {
  if (typeof Intl !== "undefined" && typeof Intl.Locale === "function") {
    try {
      return new Intl.Locale(locale).baseName;
    } catch {}
  }
  const parts = locale.trim().split(/[-_]/).filter(Boolean);
  return parts
    .map((part, index) => {
      if (index === 0) return part.toLowerCase();
      if (part.length === 4 && /^[a-zA-Z]{4}$/.test(part)) {
        return part[0].toUpperCase() + part.slice(1).toLowerCase();
      }
      if (part.length === 2 && /^[a-zA-Z]{2}$/.test(part)) {
        return part.toUpperCase();
      }
      return part;
    })
    .join("-");
}

function resolveLocaleChain(locale: Locale): Locale[] {
  const canonical = canonicalizeTag(locale) || locale;
  const parts = canonical.split("-").filter(Boolean);
  const chain: Locale[] = [];
  for (let i = parts.length; i > 0; i--) {
    chain.push(parts.slice(0, i).join("-"));
  }
  return chain;
}

function lookupCatalogForTag<T>(
  map: Partial<Record<Locale, T>> | undefined,
  tag: Locale,
): T | undefined {
  if (!map) return undefined;
  if (Object.hasOwn(map, tag)) {
    return map[tag];
  }
  const lower = tag.toLowerCase();
  for (const key of Object.keys(map)) {
    if (key.toLowerCase() === lower) {
      return map[key];
    }
  }
  return undefined;
}

function normalizeMessages(
  messages: ProviderMessagesByLocale | undefined,
): MessagesByLocale {
  if (!messages) return {};
  const result: MessagesByLocale = {};
  for (const [loc, catalog] of Object.entries(messages)) {
    const normalized: Catalog = {};
    for (const [key, entry] of Object.entries(catalog)) {
      normalized[key] =
        typeof entry === "string" ? { defaultMessage: entry } : entry;
    }
    result[loc] = normalized;
  }
  return result;
}

function pluralCategory(value: unknown, locale: string, ordinal = false): string {
  try {
    if (typeof Intl !== "undefined" && typeof Intl.PluralRules === "function") {
      return new Intl.PluralRules(locale, { type: ordinal ? "ordinal" : "cardinal" }).select(
        Number(value),
      );
    }
  } catch {}
  if (ordinal) {
    const mod10 = Math.abs(Number(value)) % 10;
    const mod100 = Math.abs(Number(value)) % 100;
    if (mod10 === 1 && mod100 !== 11) return "one";
    if (mod10 === 2 && mod100 !== 12) return "two";
    if (mod10 === 3 && mod100 !== 13) return "few";
    return "other";
  }
  return Number(value) === 1 ? "one" : "other";
}

function formatNumberValue(value: unknown, locale: string, rest?: string): string {
  const numeric = Number(value);
  if (!Number.isFinite(numeric)) return String(value);
  const options: Intl.NumberFormatOptions = {};
  const format = rest?.trim().toLowerCase();
  if (format === "integer") {
    options.maximumFractionDigits = 0;
  } else if (format === "percent") {
    options.style = "percent";
  } else if (format === "currency" || format === "compact") {
    if (format === "compact") options.notation = "compact";
  }
  try {
    if (typeof Intl !== "undefined" && typeof Intl.NumberFormat === "function") {
      return new Intl.NumberFormat(locale, options).format(numeric);
    }
  } catch {}
  return String(numeric);
}

function parseBranches(rest: string): {
  offset: number;
  branches: Array<{ selector: string; body: string }>;
} {
  const branches: Array<{ selector: string; body: string }> = [];
  let index = 0;
  let offset = 0;
  const offsetMatch = rest.slice(index).match(/^\s*offset:(\d+(?:\.\d+)?)\s*/);
  if (offsetMatch) {
    offset = Number(offsetMatch[1]);
    index += offsetMatch[0].length;
  }
  while (index < rest.length) {
    while (index < rest.length && /\s/.test(rest[index])) index++;
    if (index >= rest.length) break;
    const selectorStart = index;
    while (index < rest.length && rest[index] !== "{" && !/\s/.test(rest[index])) index++;
    const selector = rest.slice(selectorStart, index);
    while (index < rest.length && rest[index] !== "{") index++;
    if (index >= rest.length) break;
    index++;
    let depth = 1;
    const bodyStart = index;
    while (index < rest.length && depth > 0) {
      if (rest[index] === "{") depth++;
      else if (rest[index] === "}") depth--;
      index++;
    }
    const body = rest.slice(bodyStart, index - 1);
    branches.push({ selector, body });
  }
  return { offset, branches };
}

function renderArgument(
  name: string,
  type: string,
  rest: string | undefined,
  values: Record<string, unknown> | undefined,
  locale: string,
  poundValue?: string,
): string {
  if (!type) {
    if (values && Object.hasOwn(values, name) && values[name] !== undefined) {
      return String(values[name]);
    }
    return `{${name}}`;
  }
  if (!values || !Object.hasOwn(values, name)) {
    return `{${name}, ${type}${rest ? `, ${rest}` : ""}}`;
  }
  const value = values[name];
  if (type === "number") {
    return formatNumberValue(value, locale, rest);
  }
  if (!rest) return String(value);
  if (type === "plural" || type === "selectordinal" || type === "select") {
    const { offset, branches } = parseBranches(rest);
    let chosenBody: string | undefined;
    let effectivePound = poundValue;
    if (type === "plural" || type === "selectordinal") {
      const numeric = Number(value);
      const exact = Number.isFinite(numeric)
        ? branches.find(
            (branch) =>
              branch.selector.startsWith("=") &&
              Number(branch.selector.slice(1)) === numeric,
          )
        : undefined;
      const categoryValue = Number.isFinite(numeric) ? numeric - offset : value;
      const category = pluralCategory(
        categoryValue,
        locale,
        type === "selectordinal",
      );
      chosenBody =
        exact?.body ??
        branches.find((branch) => branch.selector === category)?.body ??
        branches.find((branch) => branch.selector === "other")?.body;
      if (Number.isFinite(numeric)) {
        effectivePound = formatNumberValue(categoryValue, locale);
      }
    } else {
      chosenBody =
        branches.find((branch) => branch.selector === String(value))?.body ??
        branches.find((branch) => branch.selector === "other")?.body;
    }
    if (chosenBody !== undefined) {
      return interpolateMessage(chosenBody, values, locale, effectivePound);
    }
  }
  return String(value);
}

function isIcuQuotable(ch: string | undefined, inChoice: boolean): boolean {
  return (
    ch === "{" ||
    ch === "}" ||
    ch === "<" ||
    ch === ">" ||
    (inChoice && ch === "#")
  );
}

function unquoteIcuNoValues(template: string): string {
  if (!template.includes("'")) {
    return template;
  }
  let out = "";
  let index = 0;
  while (index < template.length) {
    const ch = template[index];
    if (ch === "{") {
      // An unquoted placeholder means formatting with no values would fail;
      // return the raw template unchanged, matching upstream resolve.ts.
      return template;
    }
    if (ch === "'") {
      const next = template[index + 1];
      if (next === "'") {
        out += "'";
        index += 2;
      } else if (isIcuQuotable(next, false)) {
        index++;
        while (index < template.length) {
          if (template[index] === "'") {
            if (template[index + 1] === "'") {
              out += "'";
              index += 2;
              continue;
            }
            index++;
            break;
          }
          out += template[index++];
        }
      } else {
        out += ch;
        index++;
      }
    } else {
      out += ch;
      index++;
    }
  }
  return out;
}

function interpolateMessage(
  template: string,
  values?: Record<string, unknown>,
  locale = "en",
  poundValue?: string,
): string {
  if (!values) {
    return unquoteIcuNoValues(template);
  }
  const inChoice = poundValue !== undefined;
  let out = "";
  let index = 0;
  while (index < template.length) {
    const ch = template[index];
    if (ch === "'") {
      const next = template[index + 1];
      if (next === "'") {
        out += "'";
        index += 2;
        continue;
      }
      if (isIcuQuotable(next, inChoice)) {
        index++;
        while (index < template.length) {
          if (template[index] === "'") {
            if (template[index + 1] === "'") {
              out += "'";
              index += 2;
              continue;
            }
            index++;
            break;
          }
          out += template[index++];
        }
        continue;
      }
      out += ch;
      index++;
      continue;
    }
    if (ch === "#" && poundValue !== undefined) {
      out += poundValue;
      index++;
      continue;
    }
    if (ch !== "{") {
      out += ch;
      index++;
      continue;
    }
    // Find the matching closing brace, honoring nesting.
    let depth = 1;
    let cursor = index + 1;
    while (cursor < template.length && depth > 0) {
      if (template[cursor] === "'") {
        const next = template[cursor + 1];
        if (next === "'") {
          cursor += 2;
          continue;
        }
        if (isIcuQuotable(next, true)) {
          cursor++;
          while (cursor < template.length) {
            if (template[cursor] === "'") {
              if (template[cursor + 1] === "'") {
                cursor += 2;
                continue;
              }
              cursor++;
              break;
            }
            cursor++;
          }
          continue;
        }
      }
      if (template[cursor] === "{") depth++;
      else if (template[cursor] === "}") depth--;
      cursor++;
    }
    if (depth !== 0) {
      out += template.slice(index);
      break;
    }
    const inner = template.slice(index + 1, cursor - 1);
    const firstComma = inner.indexOf(",");
    if (firstComma === -1) {
      out += renderArgument(inner.trim(), "", undefined, values, locale, poundValue);
    } else {
      const name = inner.slice(0, firstComma).trim();
      const remainder = inner.slice(firstComma + 1);
      const secondComma = remainder.indexOf(",");
      const type = (secondComma === -1 ? remainder : remainder.slice(0, secondComma)).trim();
      const rest = secondComma === -1 ? undefined : remainder.slice(secondComma + 1).trim();
      out += renderArgument(name, type, rest, values, locale, poundValue);
    }
    index = cursor;
  }
  return out;
}

function createTranslator(
  locale: Locale,
  messages?: ProviderMessagesByLocale,
  overrides?: Overrides,
): TranslatorFn {
  const chain = resolveLocaleChain(locale);
  const lookup: Record<string, string> = {};

  if (overrides) {
    for (const tag of chain) {
      const catalog = lookupCatalogForTag(overrides, tag);
      if (catalog) {
        for (const [key, value] of Object.entries(catalog)) {
          if (lookup[key] === undefined && value != null) {
            lookup[key] = value;
          }
        }
      }
    }
  }

  if (messages) {
    for (const tag of chain) {
      const catalog = lookupCatalogForTag(messages, tag);
      if (catalog) {
        for (const [key, entry] of Object.entries(catalog)) {
          const message =
            typeof entry === "string" ? entry : entry?.defaultMessage;
          if (lookup[key] === undefined && message != null) {
            lookup[key] = message;
          }
        }
      }
    }
  }

  // Shipped catalogs fill gaps after caller messages/overrides.
  for (const tag of chain) {
    const catalog = lookupCatalogForTag(shippedCatalogs, tag);
    if (catalog) {
      for (const [key, message] of Object.entries(catalog)) {
        if (lookup[key] === undefined && message != null) {
          lookup[key] = message;
        }
        if (lookup[key] === undefined) lookup[key] = message;
      }
    }
  }

  const aliasKey = (key: string): string | undefined =>
    key === "@astryx.chatMessage.messageFrom"
      ? "@astryx.chat.messageFrom"
      : key === "@astryx.chat.messageFrom"
        ? "@astryx.chatMessage.messageFrom"
        : undefined;
  const resolveRaw = (key: string): string | undefined =>
    lookup[key] ??
    DEFAULT_ENGLISH_FALLBACK[key] ??
    (shippedCatalogs.en as RuntimeCatalog)[key];

  return (key: string, values?: Record<string, unknown>): string => {
    let raw = resolveRaw(key);
    if (raw === undefined) {
      const alias = aliasKey(key);
      if (alias) raw = resolveRaw(alias);
    }
    if (raw === undefined) {
      return key;
    }
    if (values === undefined) {
      return unquoteIcuNoValues(raw);
    }
    return interpolateMessage(raw, values, canonicalizeTag(locale) || locale);
  };
}

const defaultContextValue: InternationalizationContextValue = {
  locale: "en",
  direction: "ltr",
  calendar: "gregory",
  messages: {},
  translate: createTranslator("en"),
};

export const InternationalizationContext =
  context<InternationalizationContextValue>(defaultContextValue);

export function InternationalizationProvider(
  props: InternationalizationProviderProps,
): JSX.Element {
  const value: InternationalizationContextValue = {
    get locale() {
      return props.locale;
    },
    get direction() {
      return props.dir ?? getLocaleDirection(props.locale);
    },
    get calendar() {
      return props.calendar ?? "gregory";
    },
    get messages() {
      return normalizeMessages(props.messages);
    },
    get overrides() {
      return props.overrides;
    },
    translate(key: string, values?: Record<string, unknown>): string {
      return createTranslator(
        props.locale,
        props.messages,
        props.overrides,
      )(key, values);
    },
  };

  return (
    <InternationalizationContext.Provider value={value}>
      <NativeInternationalizationProvider
        locale={props.locale}
        dir={props.dir}
        calendar={props.calendar}
        messages={props.messages}
        overrides={props.overrides}
      >
        {props.children}
      </NativeInternationalizationProvider>
    </InternationalizationContext.Provider>
  );
}

/** Read the active BCP 47 locale tag from the nearest provider (defaults to `"en"`). */
export function useLocale(): Locale {
  return InternationalizationContext().locale;
}

/** Read the active text direction (`"ltr"` | `"rtl"`) from the nearest provider. */
export function useDirection(): "ltr" | "rtl" {
  return InternationalizationContext().direction;
}

/** Return a translator function bound to the nearest provider's locale, messages, and overrides. */
export function useTranslator(): TranslatorFn {
  const ctx = InternationalizationContext();
  return (key: string, values?: Record<string, unknown>) =>
    ctx.translate(key, values);
}

/** Return a locale-aware collator bound to the nearest provider's locale. */
export function useCollator(options?: Intl.CollatorOptions): Intl.Collator {
  const locale = InternationalizationContext().locale;
  if (typeof Intl !== "undefined" && typeof Intl.Collator === "function") {
    return new Intl.Collator(locale, options);
  }
  return {
    compare: (a: string, b: string) => a.localeCompare(b),
    resolvedOptions: () =>
      ({
        locale,
        usage: options?.usage ?? "sort",
        sensitivity: options?.sensitivity ?? "variant",
        ignorePunctuation: options?.ignorePunctuation ?? false,
        collation: options?.collation ?? "default",
        numeric: options?.numeric ?? false,
        caseFirst: options?.caseFirst ?? "false",
      }) as Intl.ResolvedCollatorOptions,
  };
}

/** Resolve the calendar system a date component should show. */
export function useCalendarSystem(
  calendar?: CalendarSystem,
  _source?: string,
): CalendarSystem {
  const ctx = InternationalizationContext();
  return (calendar ?? ctx.calendar ?? "gregory") as CalendarSystem;
}

/** Return a function that joins strings as a narrow conjunction list in the active locale. */
function listConjunction(items: ReadonlyArray<string>, locale: string): string {
  if (items.length <= 1) return items[0] ?? "";
  const primary = locale.split(/[-_]/)[0].toLowerCase();
  if (primary === "zh") {
    if (items.length === 2) return `${items[0]}和${items[1]}`;
    return `${items.slice(0, -1).join("、")}和${items[items.length - 1]}`;
  }
  if (primary === "ja") return items.join("、");
  if (primary === "ko") {
    if (items.length === 2) return `${items[0]} 및 ${items[1]}`;
    return `${items.slice(0, -1).join(", ")} 및 ${items[items.length - 1]}`;
  }
  if (primary === "fr") {
    if (items.length === 2) return `${items[0]} et ${items[1]}`;
    return `${items.slice(0, -1).join(", ")} et ${items[items.length - 1]}`;
  }
  if (primary === "es") {
    if (items.length === 2) return `${items[0]} y ${items[1]}`;
    return `${items.slice(0, -1).join(", ")} y ${items[items.length - 1]}`;
  }
  if (primary === "de") {
    if (items.length === 2) return `${items[0]} und ${items[1]}`;
    return `${items.slice(0, -1).join(", ")} und ${items[items.length - 1]}`;
  }
  if (primary === "pt") {
    if (items.length === 2) return `${items[0]} e ${items[1]}`;
    return `${items.slice(0, -1).join(", ")} e ${items[items.length - 1]}`;
  }
  return items.join(", ");
}

function listConjunctionParts(
  items: ReadonlyArray<string>,
  locale: string,
): ReadonlyArray<{ type: "element" | "literal"; value: string }> {
  const joined = listConjunction(items, locale);
  if (items.length <= 1) return items.length ? [{ type: "element", value: items[0] }] : [];
  const parts: Array<{ type: "element" | "literal"; value: string }> = [];
  const primary = locale.split(/[-_]/)[0].toLowerCase();
  const separators =
    primary === "zh" ? ["、", "和"] :
    primary === "ja" ? ["、"] :
    ["fr", "es", "de", "pt", "ko"].includes(primary) ? [", ", primary === "ko" ? " 및 " : primary === "fr" ? " et " : primary === "es" ? " y " : primary === "de" ? " und " : " e "] :
    [", "];
  if (joined !== items.join(", ")) {
    for (let i = 0; i < items.length; i++) {
      parts.push({ type: "element", value: items[i] });
      if (i < items.length - 1) {
        const sep = i === items.length - 2 ? separators[separators.length - 1] : separators[0];
        parts.push({ type: "literal", value: sep });
      }
    }
    return parts;
  }
  for (let i = 0; i < items.length; i++) {
    parts.push({ type: "element", value: items[i] });
    if (i < items.length - 1) parts.push({ type: "literal", value: ", " });
  }
  return parts;
}

export function useListFormatter(): (items: ReadonlyArray<string>) => string {
  return (items) => {
    const locale = InternationalizationContext().locale ?? "en";
    const primary = locale.split(/[-_]/)[0].toLowerCase();
    if (
      primary !== "zh" &&
      typeof Intl !== "undefined" &&
      typeof Intl.ListFormat === "function"
    ) {
      try {
        const format = new Intl.ListFormat(locale, {
          type: "conjunction",
          style: "narrow",
        });
        return format.format(items);
      } catch {}
    }
    return listConjunction(items, locale);
  };
}

/** Return a function that joins strings as parts (items and separators) in the active locale. */
export function useListPartsFormatter(): (
  items: ReadonlyArray<string>,
) => ReadonlyArray<{ type: "element" | "literal"; value: string }> {
  return (items) => {
    const locale = InternationalizationContext().locale ?? "en";
    const primary = locale.split(/[-_]/)[0].toLowerCase();
    if (
      primary !== "zh" &&
      typeof Intl !== "undefined" &&
      typeof Intl.ListFormat === "function" &&
      typeof (Intl.ListFormat.prototype as { formatToParts?: unknown }).formatToParts === "function"
    ) {
      try {
        const format = new Intl.ListFormat(locale, {
          type: "conjunction",
          style: "narrow",
        });
        return format.formatToParts(items);
      } catch {}
    }
    return listConjunctionParts(items, locale);
  };
}
