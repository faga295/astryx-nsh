//! Internationalization context, locale direction detection, catalog resolution, and provider.
use nsh_core::{JsonValue, prelude::*};
use std::{
    collections::HashSet,
    sync::{Mutex, OnceLock},
};

/// Writing direction for a localized subtree.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TextDirection {
    #[default]
    Ltr,
    Rtl,
}

#[derive(Clone, Copy)]
pub(crate) struct I18nContext {
    pub locale: Memo<SharedString>,
    pub direction: Memo<TextDirection>,
    pub calendar: Memo<SharedString>,
}

/// Catalog context propagated from `InternationalizationProvider` to Rust controls.
#[derive(Clone, Copy)]
pub(crate) struct TranslationContext {
    pub messages: Memo<Option<JsonValue>>,
    pub overrides: Memo<Option<JsonValue>>,
}

const RTL_SCRIPTS: &[&str] = &[
    "adlm", "arab", "armi", "avst", "chrs", "cprt", "elym", "gara", "hatr", "hebr", "hung",
    "khar", "lydi", "mand", "mani", "mend", "merc", "mero", "narb", "nbat", "nkoo", "orkh",
    "ougr", "palm", "phli", "phlp", "phnx", "prti", "rohg", "samr", "sarb", "sidt", "sogd",
    "sogo", "syrc", "thaa", "yezi",
];

const RTL_LANGUAGES: &[&str] = &[
    "ar", "dv", "fa", "ha", "he", "iw", "khw", "ks", "ku", "ps", "sd", "syr", "ug", "ur", "yi",
];

/// Determine the text direction (`Ltr` or `Rtl`) of a BCP 47 locale tag.
pub fn get_locale_direction(locale: &str) -> TextDirection {
    let trimmed = locale.trim();
    if trimmed.is_empty() {
        return TextDirection::Ltr;
    }
    let mut parts = trimmed.split(['-', '_']).filter(|part| !part.is_empty());
    let Some(language) = parts.next() else {
        return TextDirection::Ltr;
    };

    for subtag in parts {
        if subtag.len() == 4 && subtag.bytes().all(|b| b.is_ascii_alphabetic()) {
            let lower = subtag.to_ascii_lowercase();
            return if RTL_SCRIPTS.contains(&lower.as_str()) {
                TextDirection::Rtl
            } else {
                TextDirection::Ltr
            };
        }
    }

    let primary = language.to_ascii_lowercase();
    if RTL_LANGUAGES.contains(&primary.as_str()) {
        TextDirection::Rtl
    } else {
        TextDirection::Ltr
    }
}

/// Read the active locale from the nearest `InternationalizationProvider`, falling back to the host locale.
pub fn current_locale() -> SharedString {
    use_context::<I18nContext>()
        .map(|ctx| ctx.locale.get())
        .unwrap_or_else(|| SharedString::from(nsh_core::element::locale().to_string()))
}

/// Read the active text direction from the nearest `InternationalizationProvider`.
pub fn current_direction() -> TextDirection {
    use_context::<I18nContext>()
        .map(|ctx| ctx.direction.get())
        .unwrap_or_else(|| get_locale_direction(&current_locale()))
}

/// Read the active calendar system from the nearest `InternationalizationProvider`.
pub fn current_calendar() -> SharedString {
    use_context::<I18nContext>()
        .map(|ctx| ctx.calendar.get())
        .unwrap_or_else(|| SharedString::from("gregory"))
}

/// Look up a shipped built-in message by key for a locale tag and its fallback chain.
pub(crate) fn shipped_translation(locale: &str, key: &str) -> Option<&'static str> {
    for tag in locale_chain(locale) {
        let primary = tag.split(['-', '_']).next().unwrap_or(&tag).to_ascii_lowercase();
        if let Some(value) = shipped_for_language(&primary, key) {
            return Some(value);
        }
    }
    None
}

fn shipped_for_language(language: &str, key: &str) -> Option<&'static str> {
    let table: &[(&str, &str)] = match language {
        "fr" => FR,
        "es" => ES,
        "de" => DE,
        "ja" => JA,
        "ko" => KO,
        "pt" => PT,
        "ar" => AR,
        "zh" => ZH,
        "en" => EN,
        _ => return None,
    };
    table
        .iter()
        .find(|(candidate, _)| *candidate == key)
        .map(|(_, value)| *value)
}

const EN: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "Select…"),
    ("@astryx.selector.searchPlaceholder", "Search…"),
    ("@astryx.selector.empty", "No options"),
    ("@astryx.selector.emptySearchResults", "No results found"),
    ("@astryx.selector.searchOptions", "Search options"),
    ("@astryx.selector.resultCount", "{count} results"),
    ("@astryx.selector.clearLabel", "Clear {label}"),
    ("@astryx.field.required", "Required"),
    ("@astryx.field.optional", "Optional"),
    ("@astryx.field.labelTooltip", "About {label}"),
    ("@astryx.inputClearButton.tooltip", "Clear"),
    ("@astryx.input.readOnly", "Read only"),
    ("@astryx.input.invalid", "Invalid value"),
    ("@astryx.input.statusButton.warning", "Warning details"),
    ("@astryx.input.statusButton.error", "Error details"),
    ("@astryx.input.statusButton.success", "Success details"),
    ("@astryx.spinner.loading", "Loading"),
    ("@astryx.chat.composer.placeholder", "Type a message…"),
    ("@astryx.chat.composerInput.label", "Message input"),
    ("@astryx.chatSendButton.send", "Send"),
    ("@astryx.chatSendButton.stop", "Stop"),
    ("@astryx.chatDictationButton.startDictation", "Start dictation"),
    ("@astryx.chatDictationButton.stopDictation", "Stop dictation"),
    ("@astryx.chatLayout.newMessages", "New messages"),
    ("@astryx.chatLayoutScrollButton.scrollToBottom", "Scroll to bottom"),
    ("@astryx.chatToolCalls.groupLabel", "{count} tool calls"),
    ("@astryx.chatToolCalls.status.pending", "Pending"),
    ("@astryx.chatToolCalls.status.running", "Running"),
    ("@astryx.chatToolCalls.status.complete", "Complete"),
    ("@astryx.chatToolCalls.status.error", "Failed"),
    ("@astryx.chatToolCalls.error", "Failed: {message}"),
    ("@astryx.chat.status.sending", "Sending"),
    ("@astryx.chat.status.sent", "Sent"),
    ("@astryx.chat.status.delivered", "Delivered"),
    ("@astryx.chat.status.read", "Read"),
    ("@astryx.chat.status.failed", "Failed"),
    ("@astryx.chat.messageFrom", "Message from {sender}"),
    ("@astryx.chat.messageAriaLabel", "Message {status}"),
    ("@astryx.chat.composerDrawer.label", "Items"),
    ("@astryx.chatComposerDrawer.expand", "Expand {label}"),
    ("@astryx.chatComposerDrawer.collapse", "Collapse {label}"),
    ("@astryx.chatTriggerMenu.searching", "Loading…"),
    ("@astryx.chatTriggerMenu.noResults", "No results"),
    ("@astryx.chatTriggerMenu.suggestions", "Suggestions"),
    ("@astryx.dateInput.placeholder", "Select a date"),
    ("@astryx.dateInput.openCalendar", "Open calendar"),
    ("@astryx.dateInput.closeCalendar", "Close calendar"),
    ("@astryx.dateInput.chooseDate", "Choose date"),
    ("@astryx.dateInput.clear", "Clear {label}"),
    ("@astryx.dateInput.invalidDate", "Invalid date"),
    ("@astryx.dateInput.outOfRangeDate", "Date is outside the allowed range"),
    ("@astryx.dateInput.unavailableDate", "Date is not available"),
    ("@astryx.dateInput.unreadableDate", "Enter a valid date"),
    ("@astryx.timeInput.outOfRangeTime", "Time is outside the allowed range"),
    ("@astryx.timeInput.unreadableTime", "Enter a valid time"),
    ("@astryx.timeInput.invalidTime", "Invalid time"),
    ("@astryx.calendar.previousMonth", "Previous month"),
    ("@astryx.calendar.nextMonth", "Next month"),
    ("@astryx.dialog.close", "Close"),
    ("@astryx.alertDialog.cancel", "Cancel"),
    ("@astryx.common.close", "Close"),
    ("@astryx.common.cancel", "Cancel"),
    ("@astryx.common.confirm", "Confirm"),
    ("@astryx.chart.bottomAxisTitle", "Bottom axis: {title}"),
    ("@astryx.chart.leftAxisTitle", "Left axis: {title}"),
    ("@astryx.codeDiff.added", "Added"),
    ("@astryx.codeDiff.addedCount", "+{count, number}"),
    ("@astryx.codeDiff.binary", "Binary file not shown"),
    ("@astryx.codeDiff.columnChange", "Change"),
    ("@astryx.codeDiff.columnCode", "Code"),
    ("@astryx.codeDiff.columnNewCode", "Changed code"),
    ("@astryx.codeDiff.columnNewLine", "Changed line number"),
    ("@astryx.codeDiff.columnOldCode", "Original code"),
    ("@astryx.codeDiff.columnOldLine", "Original line number"),
    ("@astryx.codeDiff.hideFullDiff", "Hide full diff"),
    ("@astryx.codeDiff.label", "Diff"),
    (
        "@astryx.codeDiff.largeChange",
        "Large change: {count, plural, one {# line} other {# lines}}",
    ),
    (
        "@astryx.codeDiff.lineNumberButton",
        "{side, select, old {Original line {line, number}} other {Changed line {line, number}}}",
    ),
    ("@astryx.codeDiff.noChanges", "No content changes"),
    ("@astryx.codeDiff.removed", "Removed"),
    ("@astryx.codeDiff.removedCount", "−{count, number}"),
    ("@astryx.codeDiff.renamedPath", "{oldPath} → {newPath}"),
    ("@astryx.codeDiff.showFullDiff", "Show full diff"),
    (
        "@astryx.codeDiff.stats",
        "{added, plural, one {# line added} other {# lines added}}, {removed, plural, one {# line removed} other {# lines removed}}",
    ),
    ("@astryx.codeDiff.statusAdded", "Added"),
    ("@astryx.codeDiff.statusDeleted", "Deleted"),
    ("@astryx.codeDiff.statusRenamed", "Renamed"),
    ("@astryx.kbd.key.down", "Down arrow"),
    ("@astryx.kbd.key.left", "Left arrow"),
    ("@astryx.kbd.key.right", "Right arrow"),
    ("@astryx.kbd.key.up", "Up arrow"),
    ("@astryx.keyboardHint.toNavigate", "to navigate"),
    (
        "@astryx.list.reorderHintKeyboard",
        "Press Space or Enter, then the arrow keys to move this item one place at a time. Press Escape when you are done.",
    ),
    ("@astryx.list.reorderNotMoved", "Can't move {label}"),
    ("@astryx.richTextEditor.linkPopover.edit", "Edit link"),
    ("@astryx.richTextEditor.linkPopover.label", "Link"),
    (
        "@astryx.richTextEditor.linkPopover.openInNewTab",
        "Open in new tab",
    ),
    (
        "@astryx.richTextEditor.selectionToolbar.label",
        "Selected text",
    ),
];

const FR: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "Sélectionner…"),
    ("@astryx.selector.searchPlaceholder", "Rechercher…"),
    ("@astryx.selector.empty", "Aucune option"),
    ("@astryx.selector.emptySearchResults", "Aucun résultat trouvé"),
    ("@astryx.selector.searchOptions", "Rechercher des options"),
    ("@astryx.selector.resultCount", "{count} résultats"),
    ("@astryx.selector.clearLabel", "Effacer {label}"),
    ("@astryx.field.required", "Obligatoire"),
    ("@astryx.field.optional", "Facultatif"),
    ("@astryx.field.labelTooltip", "À propos de {label}"),
    ("@astryx.inputClearButton.tooltip", "Effacer"),
    ("@astryx.input.readOnly", "Lecture seule"),
    ("@astryx.input.invalid", "Valeur invalide"),
    ("@astryx.input.statusButton.warning", "Détails de l'avertissement"),
    ("@astryx.input.statusButton.error", "Détails de l'erreur"),
    ("@astryx.input.statusButton.success", "Détails du succès"),
    ("@astryx.spinner.loading", "Chargement"),
    ("@astryx.chat.composer.placeholder", "Écrivez un message…"),
    ("@astryx.chat.composerInput.label", "Saisie du message"),
    ("@astryx.chatSendButton.send", "Envoyer"),
    ("@astryx.chatSendButton.stop", "Arrêter"),
    ("@astryx.chatDictationButton.startDictation", "Démarrer la dictée"),
    ("@astryx.chatDictationButton.stopDictation", "Arrêter la dictée"),
    ("@astryx.chatLayout.newMessages", "Nouveaux messages"),
    ("@astryx.chatLayoutScrollButton.scrollToBottom", "Défiler vers le bas"),
    ("@astryx.chatToolCalls.groupLabel", "{count} appels d’outils"),
    ("@astryx.chatToolCalls.status.pending", "En attente"),
    ("@astryx.chatToolCalls.status.running", "En cours"),
    ("@astryx.chatToolCalls.status.complete", "Terminé"),
    ("@astryx.chatToolCalls.status.error", "Échec"),
    ("@astryx.chatToolCalls.error", "Échec : {message}"),
    ("@astryx.chat.status.sending", "Envoi…"),
    ("@astryx.chat.status.sent", "Envoyé"),
    ("@astryx.chat.status.delivered", "Distribué"),
    ("@astryx.chat.status.read", "Lu"),
    ("@astryx.chat.status.failed", "Échec"),
    ("@astryx.chat.messageFrom", "Message de {sender}"),
    ("@astryx.chat.messageAriaLabel", "Message {status}"),
    ("@astryx.chat.composerDrawer.label", "Éléments"),
    ("@astryx.chatComposerDrawer.expand", "Développer {label}"),
    ("@astryx.chatComposerDrawer.collapse", "Réduire {label}"),
    ("@astryx.chatTriggerMenu.searching", "Chargement…"),
    ("@astryx.chatTriggerMenu.noResults", "Aucun résultat"),
    ("@astryx.chatTriggerMenu.suggestions", "Suggestions"),
    ("@astryx.dateInput.placeholder", "Sélectionner une date"),
    ("@astryx.dateInput.openCalendar", "Ouvrir le calendrier"),
    ("@astryx.dateInput.closeCalendar", "Fermer le calendrier"),
    ("@astryx.dateInput.chooseDate", "Choisir une date"),
    ("@astryx.dateInput.clear", "Effacer {label}"),
    ("@astryx.dateInput.invalidDate", "Date invalide"),
    ("@astryx.dateInput.outOfRangeDate", "La date est en dehors de la plage autorisée"),
    ("@astryx.dateInput.unavailableDate", "La date n’est pas disponible"),
    ("@astryx.dateInput.unreadableDate", "Saisissez une date valide"),
    ("@astryx.timeInput.outOfRangeTime", "L’heure est en dehors de la plage autorisée"),
    ("@astryx.timeInput.unreadableTime", "Saisissez une heure valide"),
    ("@astryx.timeInput.invalidTime", "Heure invalide"),
    ("@astryx.calendar.previousMonth", "Mois précédent"),
    ("@astryx.calendar.nextMonth", "Mois suivant"),
    ("@astryx.dialog.close", "Fermer"),
    ("@astryx.alertDialog.cancel", "Annuler"),
    ("@astryx.common.close", "Fermer"),
    ("@astryx.common.cancel", "Annuler"),
    ("@astryx.common.confirm", "Confirmer"),
];

const ES: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "Seleccionar…"),
    ("@astryx.selector.searchPlaceholder", "Buscar…"),
    ("@astryx.selector.empty", "Sin opciones"),
    ("@astryx.selector.emptySearchResults", "No se encontraron resultados"),
    ("@astryx.field.required", "Obligatorio"),
    ("@astryx.field.optional", "Opcional"),
    ("@astryx.inputClearButton.tooltip", "Borrar"),
    ("@astryx.input.readOnly", "Solo lectura"),
    ("@astryx.spinner.loading", "Cargando"),
    ("@astryx.chatSendButton.send", "Enviar"),
    ("@astryx.chatSendButton.stop", "Detener"),
    ("@astryx.common.close", "Cerrar"),
    ("@astryx.common.cancel", "Cancelar"),
    ("@astryx.common.confirm", "Confirmar"),
];

const DE: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "Auswählen…"),
    ("@astryx.selector.searchPlaceholder", "Suchen…"),
    ("@astryx.selector.empty", "Keine Optionen"),
    ("@astryx.selector.emptySearchResults", "Keine Ergebnisse gefunden"),
    ("@astryx.field.required", "Erforderlich"),
    ("@astryx.field.optional", "Optional"),
    ("@astryx.inputClearButton.tooltip", "Leeren"),
    ("@astryx.input.readOnly", "Nur lesen"),
    ("@astryx.spinner.loading", "Wird geladen"),
    ("@astryx.chatSendButton.send", "Senden"),
    ("@astryx.chatSendButton.stop", "Stopp"),
    ("@astryx.common.close", "Schließen"),
    ("@astryx.common.cancel", "Abbrechen"),
    ("@astryx.common.confirm", "Bestätigen"),
];

const JA: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "選択…"),
    ("@astryx.selector.searchPlaceholder", "検索…"),
    ("@astryx.selector.empty", "オプションなし"),
    ("@astryx.selector.emptySearchResults", "結果が見つかりません"),
    ("@astryx.field.required", "必須"),
    ("@astryx.field.optional", "任意"),
    ("@astryx.inputClearButton.tooltip", "クリア"),
    ("@astryx.input.readOnly", "読み取り専用"),
    ("@astryx.spinner.loading", "読み込み中"),
    ("@astryx.chatSendButton.send", "送信"),
    ("@astryx.chatSendButton.stop", "停止"),
    ("@astryx.common.close", "閉じる"),
    ("@astryx.common.cancel", "キャンセル"),
    ("@astryx.common.confirm", "確認"),
];

const KO: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "선택…"),
    ("@astryx.selector.searchPlaceholder", "검색…"),
    ("@astryx.selector.empty", "옵션 없음"),
    ("@astryx.selector.emptySearchResults", "결과를 찾을 수 없음"),
    ("@astryx.field.required", "필수"),
    ("@astryx.field.optional", "선택 사항"),
    ("@astryx.inputClearButton.tooltip", "지우기"),
    ("@astryx.input.readOnly", "읽기 전용"),
    ("@astryx.spinner.loading", "불러오는 중"),
    ("@astryx.chatSendButton.send", "보내기"),
    ("@astryx.chatSendButton.stop", "중지"),
    ("@astryx.common.close", "닫기"),
    ("@astryx.common.cancel", "취소"),
    ("@astryx.common.confirm", "확인"),
];

const PT: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "Selecionar…"),
    ("@astryx.selector.searchPlaceholder", "Pesquisar…"),
    ("@astryx.selector.empty", "Nenhuma opção"),
    ("@astryx.selector.emptySearchResults", "Nenhum resultado encontrado"),
    ("@astryx.field.required", "Obrigatório"),
    ("@astryx.field.optional", "Opcional"),
    ("@astryx.inputClearButton.tooltip", "Limpar"),
    ("@astryx.input.readOnly", "Somente leitura"),
    ("@astryx.spinner.loading", "Carregando"),
    ("@astryx.chatSendButton.send", "Enviar"),
    ("@astryx.chatSendButton.stop", "Parar"),
    ("@astryx.common.close", "Fechar"),
    ("@astryx.common.cancel", "Cancelar"),
    ("@astryx.common.confirm", "Confirmar"),
];

const AR: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "اختر…"),
    ("@astryx.selector.searchPlaceholder", "بحث…"),
    ("@astryx.selector.empty", "لا توجد خيارات"),
    ("@astryx.selector.emptySearchResults", "لا توجد نتائج"),
    ("@astryx.field.required", "مطلوب"),
    ("@astryx.field.optional", "اختياري"),
    ("@astryx.inputClearButton.tooltip", "مسح"),
    ("@astryx.input.readOnly", "للقراءة فقط"),
    ("@astryx.spinner.loading", "جارٍ التحميل"),
    ("@astryx.chatSendButton.send", "إرسال"),
    ("@astryx.chatSendButton.stop", "إيقاف"),
    ("@astryx.common.close", "إغلاق"),
    ("@astryx.common.cancel", "إلغاء"),
    ("@astryx.common.confirm", "تأكيد"),
];

const ZH: &[(&str, &str)] = &[
    ("@astryx.selector.placeholder", "请选择…"),
    ("@astryx.selector.searchPlaceholder", "搜索…"),
    ("@astryx.selector.empty", "没有选项"),
    ("@astryx.selector.emptySearchResults", "无搜索结果"),
    ("@astryx.selector.searchOptions", "搜索选项"),
    ("@astryx.selector.resultCount", "{count} 条结果"),
    ("@astryx.selector.clearLabel", "清除 {label}"),
    ("@astryx.field.required", "必填"),
    ("@astryx.field.optional", "可选"),
    ("@astryx.field.labelTooltip", "关于 {label}"),
    ("@astryx.inputClearButton.tooltip", "清除"),
    ("@astryx.input.readOnly", "只读"),
    ("@astryx.input.invalid", "值无效"),
    ("@astryx.input.statusButton.warning", "警告详情"),
    ("@astryx.input.statusButton.error", "错误详情"),
    ("@astryx.input.statusButton.success", "成功详情"),
    ("@astryx.spinner.loading", "加载中"),
    ("@astryx.chat.composer.placeholder", "输入消息…"),
    ("@astryx.chat.composerInput.label", "消息输入框"),
    ("@astryx.chatSendButton.send", "发送"),
    ("@astryx.chatSendButton.stop", "停止"),
    ("@astryx.chatDictationButton.startDictation", "开始语音输入"),
    ("@astryx.chatDictationButton.stopDictation", "停止语音输入"),
    ("@astryx.chatLayout.newMessages", "新消息"),
    ("@astryx.chatLayoutScrollButton.scrollToBottom", "滚动到底部"),
    ("@astryx.chatToolCalls.groupLabel", "{count} 次工具调用"),
    ("@astryx.chatToolCalls.status.pending", "等待中"),
    ("@astryx.chatToolCalls.status.running", "运行中"),
    ("@astryx.chatToolCalls.status.complete", "已完成"),
    ("@astryx.chatToolCalls.status.error", "失败"),
    ("@astryx.chatToolCalls.error", "失败：{message}"),
    ("@astryx.chat.status.sending", "发送中"),
    ("@astryx.chat.status.sent", "已发送"),
    ("@astryx.chat.status.delivered", "已送达"),
    ("@astryx.chat.status.read", "已读"),
    ("@astryx.chat.status.failed", "发送失败"),
    ("@astryx.chat.composerDrawer.label", "项目"),
    ("@astryx.chatComposerDrawer.expand", "展开 {label}"),
    ("@astryx.chatComposerDrawer.collapse", "收起 {label}"),
    ("@astryx.chatTriggerMenu.searching", "加载中…"),
    ("@astryx.chatTriggerMenu.noResults", "无结果"),
    ("@astryx.chatTriggerMenu.suggestions", "建议"),
    ("@astryx.dateInput.placeholder", "选择日期"),
    ("@astryx.dateInput.openCalendar", "打开日历"),
    ("@astryx.dateInput.closeCalendar", "关闭日历"),
    ("@astryx.dateInput.chooseDate", "选择日期"),
    ("@astryx.dateInput.clear", "清除 {label}"),
    ("@astryx.dateInput.invalidDate", "日期无效"),
    ("@astryx.dateInput.outOfRangeDate", "日期超出允许范围"),
    ("@astryx.dateInput.unavailableDate", "该日期不可选"),
    ("@astryx.dateInput.unreadableDate", "请输入有效日期"),
    ("@astryx.timeInput.outOfRangeTime", "时间超出允许范围"),
    ("@astryx.timeInput.unreadableTime", "请输入有效时间"),
    ("@astryx.timeInput.invalidTime", "时间无效"),
    ("@astryx.calendar.previousMonth", "上个月"),
    ("@astryx.calendar.nextMonth", "下个月"),
    ("@astryx.dialog.close", "关闭"),
    ("@astryx.alertDialog.cancel", "取消"),
    ("@astryx.common.close", "关闭"),
    ("@astryx.common.cancel", "取消"),
    ("@astryx.common.confirm", "确认"),
    ("@astryx.chart.bottomAxisTitle", "底部坐标轴：{title}"),
    ("@astryx.chart.leftAxisTitle", "左侧坐标轴：{title}"),
    ("@astryx.codeDiff.added", "已添加"),
    ("@astryx.codeDiff.addedCount", "+{count, number}"),
    ("@astryx.codeDiff.binary", "不显示二进制文件"),
    ("@astryx.codeDiff.columnChange", "更改"),
    ("@astryx.codeDiff.columnCode", "代码"),
    ("@astryx.codeDiff.columnNewCode", "更改后的代码"),
    ("@astryx.codeDiff.columnNewLine", "更改后行号"),
    ("@astryx.codeDiff.columnOldCode", "原始代码"),
    ("@astryx.codeDiff.columnOldLine", "原始行号"),
    ("@astryx.codeDiff.hideFullDiff", "隐藏完整差异"),
    ("@astryx.codeDiff.label", "差异"),
    (
        "@astryx.codeDiff.largeChange",
        "大幅更改：{count, plural, other {# 行}}",
    ),
    (
        "@astryx.codeDiff.lineNumberButton",
        "{side, select, old {原始第 {line, number} 行} other {更改后第 {line, number} 行}}",
    ),
    ("@astryx.codeDiff.noChanges", "无内容更改"),
    ("@astryx.codeDiff.removed", "已删除"),
    ("@astryx.codeDiff.removedCount", "−{count, number}"),
    ("@astryx.codeDiff.renamedPath", "{oldPath} → {newPath}"),
    ("@astryx.codeDiff.showFullDiff", "显示完整差异"),
    (
        "@astryx.codeDiff.stats",
        "{added, plural, other {新增 # 行}}，{removed, plural, other {删除 # 行}}",
    ),
    ("@astryx.codeDiff.statusAdded", "已添加"),
    ("@astryx.codeDiff.statusDeleted", "已删除"),
    ("@astryx.codeDiff.statusRenamed", "已重命名"),
    ("@astryx.kbd.key.down", "下箭头"),
    ("@astryx.kbd.key.left", "左箭头"),
    ("@astryx.kbd.key.right", "右箭头"),
    ("@astryx.kbd.key.up", "上箭头"),
    ("@astryx.keyboardHint.toNavigate", "进行导航"),
    (
        "@astryx.list.reorderHintKeyboard",
        "按空格键或 Enter 键，然后使用方向键一次移动一个位置。完成后按 Escape 键。",
    ),
    ("@astryx.list.reorderNotMoved", "无法移动 {label}"),
    ("@astryx.richTextEditor.linkPopover.edit", "编辑链接"),
    ("@astryx.richTextEditor.linkPopover.label", "链接"),
    ("@astryx.richTextEditor.linkPopover.openInNewTab", "在新标签页中打开"),
    ("@astryx.richTextEditor.selectionToolbar.label", "所选文本"),
];

fn key_aliases(key: &str) -> &'static [&'static str] {
    match key {
        "@astryx.chatMessage.messageFrom" => &["@astryx.chat.messageFrom"],
        "@astryx.chat.messageFrom" => &["@astryx.chatMessage.messageFrom"],
        _ => &[],
    }
}

/// Resolve a message key through overrides, supplied messages, shipped catalogs, and English fallback.
pub(crate) fn resolve_message(
    locale: &str,
    messages: Option<&JsonValue>,
    overrides: Option<&JsonValue>,
    key: &str,
    fallback_en: &str,
) -> Option<String> {
    let chain = locale_chain(locale);
    let aliases = key_aliases(key);
    if let Some(value) = lookup_catalog(overrides, &chain, key, false) {
        return Some(value);
    }
    for alias in aliases {
        if let Some(value) = lookup_catalog(overrides, &chain, alias, false) {
            return Some(value);
        }
    }
    if let Some(value) = lookup_catalog(messages, &chain, key, true) {
        return Some(value);
    }
    for alias in aliases {
        if let Some(value) = lookup_catalog(messages, &chain, alias, true) {
            return Some(value);
        }
    }
    if let Some(value) = shipped_translation(locale, key) {
        return Some(value.to_owned());
    }
    for alias in aliases {
        if let Some(value) = shipped_translation(locale, alias) {
            return Some(value.to_owned());
        }
    }
    if key == fallback_en {
        return None;
    }
    None
}

fn locale_chain(locale: &str) -> Vec<String> {
    let normalized = locale.trim().replace('_', "-");
    if normalized.is_empty() {
        return vec!["en".into()];
    }
    let parts: Vec<&str> = normalized.split('-').filter(|p| !p.is_empty()).collect();
    let mut chain = Vec::with_capacity(parts.len());
    for len in (1..=parts.len()).rev() {
        chain.push(parts[..len].join("-"));
    }
    chain
}

fn object_get_case_insensitive<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    let object = value.as_object()?;
    if let Some(v) = object.get(key) {
        return Some(v);
    }
    let lower = key.to_ascii_lowercase();
    object
        .iter()
        .find(|(candidate, _)| candidate.to_ascii_lowercase() == lower)
        .map(|(_, v)| v)
}

fn catalog_value(value: &JsonValue, allow_entry: bool) -> Option<String> {
    if let Some(s) = value.as_str() {
        return Some(s.to_owned());
    }
    if allow_entry {
        if let Some(entry) = value.as_object() {
            if let Some(default) = entry.get("defaultMessage").and_then(JsonValue::as_str) {
                return Some(default.to_owned());
            }
        }
    }
    None
}

fn lookup_catalog(
    catalog: Option<&JsonValue>,
    chain: &[String],
    key: &str,
    allow_entry: bool,
) -> Option<String> {
    let catalog = catalog?;
    // Flat runtime catalog for direct native callers.
    if let Some(value) = object_get_case_insensitive(catalog, key) {
        if let Some(found) = catalog_value(value, allow_entry) {
            return Some(found);
        }
    }
    for tag in chain {
        let Some(locale_catalog) = object_get_case_insensitive(catalog, tag) else {
            continue;
        };
        let Some(value) = object_get_case_insensitive(locale_catalog, key) else {
            continue;
        };
        if let Some(found) = catalog_value(value, allow_entry) {
            return Some(found);
        }
    }
    None
}

fn intern(value: String) -> &'static str {
    static CACHE: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashSet::new()));
    let mut guard = cache.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(existing) = guard.get(value.as_str()) {
        return *existing;
    }
    let leaked: &'static str = Box::leak(value.into_boxed_str());
    guard.insert(leaked);
    leaked
}

fn translate_key_raw(key: &str, fallback_en: &str, fallback_zh: &str) -> String {
    let locale = current_locale();
    let ctx = use_context::<TranslationContext>();
    let messages = ctx.and_then(|ctx| ctx.messages.get());
    let overrides = ctx.and_then(|ctx| ctx.overrides.get());
    if let Some(value) = resolve_message(
        locale.as_ref(),
        messages.as_ref(),
        overrides.as_ref(),
        key,
        fallback_en,
    ) {
        return value;
    }
    let primary = locale
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if primary == "zh" {
        fallback_zh
    } else {
        fallback_en
    }
    .to_owned()
}

/// Translate a message key using the current provider context.
pub(crate) fn translate_key(key: &str, fallback_en: &str, fallback_zh: &str) -> SharedString {
    unquote_icu_no_values(&translate_key_raw(key, fallback_en, fallback_zh)).into()
}

/// Interpolate values and ICU plural/select templates into a translated string.
pub(crate) fn translate_key_with(
    key: &str,
    fallback_en: &str,
    fallback_zh: &str,
    values: &[(&str, &str)],
) -> SharedString {
    let text = translate_key_raw(key, fallback_en, fallback_zh);
    let locale = current_locale().to_lowercase();
    format_icu_message(&text, values, &locale, None).into()
}

fn is_icu_quotable(ch: char, in_choice: bool) -> bool {
    matches!(ch, '{' | '}' | '<' | '>') || (in_choice && ch == '#')
}

fn unquote_icu_no_values(template: &str) -> String {
    if !template.contains('\'') {
        return template.to_owned();
    }
    let mut out = String::with_capacity(template.len());
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '{' {
            // An unquoted placeholder means formatting with no values would fail;
            // return the raw template unchanged, matching upstream resolve.ts.
            return template.to_owned();
        }
        if ch == '\'' {
            match chars.peek().copied() {
                Some('\'') => {
                    out.push('\'');
                    chars.next();
                }
                Some(next) if is_icu_quotable(next, false) => {
                    while let Some(quoted) = chars.next() {
                        if quoted == '\'' {
                            if chars.peek() == Some(&'\'') {
                                out.push('\'');
                                chars.next();
                            } else {
                                break;
                            }
                        } else {
                            out.push(quoted);
                        }
                    }
                }
                _ => out.push('\''),
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn find_matching_brace(template: &str, start: usize) -> Option<usize> {
    let mut depth = 1usize;
    let mut chars = template[start..].char_indices().peekable();
    while let Some((offset, ch)) = chars.next() {
        match ch {
            '\'' => match chars.peek().copied() {
                Some((_, '\'')) => {
                    chars.next();
                }
                Some((_, next)) if is_icu_quotable(next, true) => {
                    while let Some((_, quoted)) = chars.next() {
                        if quoted == '\'' {
                            if matches!(chars.peek(), Some((_, '\''))) {
                                chars.next();
                            } else {
                                break;
                            }
                        }
                    }
                }
                _ => {}
            },
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(start + offset);
                }
            }
            _ => {}
        }
    }
    None
}

fn split_top_level<'a>(input: &'a str, limit: usize) -> Vec<&'a str> {
    let mut parts = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    for (index, ch) in input.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            ',' if depth == 0 && parts.len() < limit => {
                parts.push(&input[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&input[start..]);
    parts
}

fn format_icu_number(value: f64) -> String {
    if !value.is_finite() {
        return value.to_string();
    }
    let negative = value < 0.0;
    let abs = value.abs();
    let rounded = (abs * 1_000_000.0).round() / 1_000_000.0;
    let integer = rounded.trunc() as i64;
    let fraction = rounded - integer as f64;
    let digits = integer.abs().to_string();
    let mut grouped = String::new();
    for (index, ch) in digits.chars().rev().enumerate() {
        if index > 0 && index % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(ch);
    }
    let grouped: String = grouped.chars().rev().collect();
    let mut out = if integer < 0 && grouped != "0" {
        format!("-{grouped}")
    } else {
        grouped
    };
    if fraction.abs() > 1e-9 {
        let frac = format!("{:.6}", rounded - integer as f64);
        let frac = frac.trim_start_matches('0').trim_end_matches('0');
        out.push_str(frac);
    }
    let _ = negative;
    out
}

fn plural_category(value: f64, locale: &str, ordinal: bool) -> &'static str {
    let abs = value.abs();
    if ordinal {
        let rounded = abs.round() as i64;
        let mod10 = rounded % 10;
        let mod100 = rounded % 100;
        return if mod10 == 1 && mod100 != 11 {
            "one"
        } else if mod10 == 2 && mod100 != 12 {
            "two"
        } else if mod10 == 3 && mod100 != 13 {
            "few"
        } else {
            "other"
        };
    }
    let primary = locale.split(['-', '_']).next().unwrap_or("en");
    match primary {
        "zh" | "ja" | "ko" | "th" | "vi" | "id" | "ms" => "other",
        "fr" => {
            if abs < 2.0 {
                "one"
            } else {
                "other"
            }
        }
        "pt" => {
            if abs < 2.0 {
                "one"
            } else {
                "other"
            }
        }
        "ar" => {
            if abs == 0.0 {
                "zero"
            } else if abs == 1.0 {
                "one"
            } else if abs == 2.0 {
                "two"
            } else if abs.fract() == 0.0 && abs % 100.0 >= 3.0 && abs % 100.0 <= 10.0 {
                "few"
            } else if abs.fract() == 0.0 && abs % 100.0 >= 11.0 {
                "many"
            } else {
                "other"
            }
        }
        _ => {
            if abs == 1.0 {
                "one"
            } else {
                "other"
            }
        }
    }
}

fn find_arg<'a>(args: &'a [(&str, &str)], name: &str) -> Option<&'a str> {
    args.iter()
        .find(|(candidate, _)| *candidate == name)
        .map(|(_, value)| *value)
}

fn parse_icu_branches(rest: &str) -> (f64, Vec<(String, String)>) {
    let mut offset = 0.0;
    let mut index = 0usize;
    let trimmed = rest.trim_start();
    index += rest.len() - trimmed.len();
    if let Some(after) = trimmed.strip_prefix("offset:") {
        let end = after
            .find(|c: char| c.is_whitespace())
            .unwrap_or(after.len());
        if let Ok(value) = after[..end].parse::<f64>() {
            offset = value;
        }
        index += "offset:".len() + end;
    }
    let mut branches = Vec::new();
    let bytes = rest.as_bytes();
    while index < rest.len() {
        while index < rest.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= rest.len() {
            break;
        }
        let selector_start = index;
        while index < rest.len()
            && !bytes[index].is_ascii_whitespace()
            && bytes[index] != b'{'
        {
            index += 1;
        }
        let selector = rest[selector_start..index].to_string();
        while index < rest.len() && bytes[index] != b'{' {
            index += 1;
        }
        if index >= rest.len() {
            break;
        }
        index += 1;
        let body_start = index;
        let Some(close_rel) = find_matching_brace(rest, index) else {
            break;
        };
        let body = rest[body_start..close_rel].to_string();
        branches.push((selector, body));
        index = close_rel + 1;
    }
    (offset, branches)
}

fn format_icu_arg(
    inner: &str,
    args: &[(&str, &str)],
    locale: &str,
    pound: Option<f64>,
) -> Option<String> {
    let parts = split_top_level(inner, 2);
    let name = parts.first()?.trim();
    if parts.len() == 1 {
        return find_arg(args, name).map(str::to_owned);
    }
    let kind = parts[1].trim();
    let rest = parts.get(2).map(|value| value.trim());
    let raw_value = find_arg(args, name)?;
    match kind {
        "number" => {
            let numeric = raw_value.trim().parse::<f64>().ok()?;
            if rest.is_some_and(|rest| rest.eq_ignore_ascii_case("integer")) {
                Some(format_icu_number(numeric.trunc()))
            } else {
                Some(format_icu_number(numeric))
            }
        }
        "plural" | "selectordinal" => {
            let rest = rest?;
            let numeric = raw_value.trim().parse::<f64>().ok();
            let (offset, branches) = parse_icu_branches(rest);
            let exact = numeric.and_then(|value| {
                branches
                    .iter()
                    .find(|(selector, _)| {
                        selector
                            .strip_prefix('=')
                            .and_then(|n| n.trim().parse::<f64>().ok())
                            .is_some_and(|n| (n - value).abs() < 1e-9)
                    })
                    .map(|(_, body)| body.clone())
            });
            let category_value = numeric.map(|value| value - offset);
            let category = match category_value {
                Some(value) => plural_category(value, locale, kind == "selectordinal"),
                None => "other",
            };
            let body = exact.or_else(|| {
                branches
                    .iter()
                    .find(|(selector, _)| selector == category)
                    .map(|(_, body)| body.clone())
            }).or_else(|| {
                branches
                    .iter()
                    .find(|(selector, _)| selector == "other")
                    .map(|(_, body)| body.clone())
            })?;
            Some(format_icu_message(&body, args, locale, category_value.or(pound)))
        }
        "select" => {
            let rest = rest?;
            let (_, branches) = parse_icu_branches(rest);
            let body = branches
                .iter()
                .find(|(selector, _)| selector == raw_value)
                .or_else(|| branches.iter().find(|(selector, _)| selector == "other"))
                .map(|(_, body)| body.as_str())?;
            Some(format_icu_message(body, args, locale, pound))
        }
        _ => None,
    }
}

fn format_icu_message(
    template: &str,
    args: &[(&str, &str)],
    locale: &str,
    pound: Option<f64>,
) -> String {
    let in_choice = pound.is_some();
    let mut out = String::new();
    let mut index = 0usize;
    while index < template.len() {
        let Some(ch) = template[index..].chars().next() else {
            break;
        };
        if ch == '\'' {
            let after = index + 1;
            let next = template[after..].chars().next();
            if next == Some('\'') {
                out.push('\'');
                index = after + 1;
                continue;
            }
            if next.is_some_and(|c| is_icu_quotable(c, in_choice)) {
                index = after;
                while index < template.len() {
                    let Some(quoted) = template[index..].chars().next() else {
                        break;
                    };
                    if quoted == '\'' {
                        let next_pos = index + 1;
                        if template[next_pos..].starts_with('\'') {
                            out.push('\'');
                            index = next_pos + 1;
                            continue;
                        }
                        index = next_pos;
                        break;
                    }
                    out.push(quoted);
                    index += quoted.len_utf8();
                }
                continue;
            }
            out.push('\'');
            index = after;
            continue;
        }
        if ch == '#' && pound.is_some() {
            out.push_str(&format_icu_number(pound.unwrap_or(0.0)));
            index += 1;
            continue;
        }
        if ch != '{' {
            out.push(ch);
            index += ch.len_utf8();
            continue;
        }
        if let Some(close) = find_matching_brace(template, index + 1) {
            let inner = &template[index + 1..close];
            if let Some(rendered) = format_icu_arg(inner, args, locale, pound) {
                out.push_str(&rendered);
            } else {
                out.push('{');
                out.push_str(inner);
                out.push('}');
            }
            index = close + 1;
        } else {
            out.push(ch);
            index += ch.len_utf8();
        }
    }
    out
}

/// Map a default English string to its Astryx catalog key, when known.
fn english_key(en: &str) -> Option<&'static str> {
    Some(match en {
        "Select…" | "Select..." => "@astryx.selector.placeholder",
        "Search…" | "Search……" => "@astryx.selector.searchPlaceholder",
        "Search options" => "@astryx.selector.searchOptions",
        "No options" => "@astryx.selector.empty",
        "No results found" | "No results" => "@astryx.selector.emptySearchResults",
        "Clear" => "@astryx.inputClearButton.tooltip",
        "Optional" => "@astryx.field.optional",
        "Required" => "@astryx.field.required",
        "Invalid value" => "@astryx.input.invalid",
        "Read only" => "@astryx.input.readOnly",
        "Error details" => "@astryx.input.statusButton.error",
        "Warning details" => "@astryx.input.statusButton.warning",
        "Success details" => "@astryx.input.statusButton.success",
        "Loading" => "@astryx.spinner.loading",
        "Type a message…" => "@astryx.chat.composer.placeholder",
        "Message input" => "@astryx.chat.composerInput.label",
        "Send" => "@astryx.chatSendButton.send",
        "Stop" => "@astryx.chatSendButton.stop",
        "Start dictation" => "@astryx.chatDictationButton.startDictation",
        "Stop dictation" => "@astryx.chatDictationButton.stopDictation",
        "New messages" => "@astryx.chatLayout.newMessages",
        "Scroll to bottom" => "@astryx.chatLayoutScrollButton.scrollToBottom",
        "Suggestions" => "@astryx.chatTriggerMenu.suggestions",
        "Loading…" => "@astryx.chatTriggerMenu.searching",
        "Items" => "@astryx.chat.composerDrawer.label",
        "Select a date" => "@astryx.dateInput.placeholder",
        "Invalid date" => "@astryx.dateInput.invalidDate",
        "Date is outside the allowed range" => "@astryx.dateInput.outOfRangeDate",
        "Date is not available" => "@astryx.dateInput.unavailableDate",
        "Enter a valid date" => "@astryx.dateInput.unreadableDate",
        "Time is outside the allowed range" => "@astryx.timeInput.outOfRangeTime",
        "Enter a valid time" => "@astryx.timeInput.unreadableTime",
        "Invalid time" => "@astryx.timeInput.invalidTime",
        "Open calendar" => "@astryx.dateInput.openCalendar",
        "Close calendar" => "@astryx.dateInput.closeCalendar",
        "Choose date" => "@astryx.dateInput.chooseDate",
        "Previous month" => "@astryx.calendar.previousMonth",
        "Next month" => "@astryx.calendar.nextMonth",
        "Close" => "@astryx.common.close",
        "Cancel" => "@astryx.common.cancel",
        "Confirm" => "@astryx.common.confirm",
        "Sending" => "@astryx.chat.status.sending",
        "Sent" => "@astryx.chat.status.sent",
        "Delivered" => "@astryx.chat.status.delivered",
        "Read" => "@astryx.chat.status.read",
        "Failed" => "@astryx.chat.status.failed",
        _ => return None,
    })
}

/// Localize a default English / Simplified Chinese label through the provider catalog.
pub(crate) fn translate_static(en: &'static str, zh: &'static str) -> &'static str {
    if en == "en" && zh == "zh" {
        let locale = current_locale();
        let primary = locale
            .split(['-', '_'])
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        return if primary == "zh" { "zh" } else { "en" };
    }
    let locale = current_locale();
    let key = english_key(en);
    let ctx = use_context::<TranslationContext>();
    let messages = ctx.and_then(|ctx| ctx.messages.get());
    let overrides = ctx.and_then(|ctx| ctx.overrides.get());
    if let Some(key) = key {
        if let Some(value) = resolve_message(
            locale.as_ref(),
            messages.as_ref(),
            overrides.as_ref(),
            key,
            en,
        ) {
            return intern(unquote_icu_no_values(&value));
        }
    }
    let primary = locale
        .split(['-', '_'])
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    if primary == "zh" {
        zh
    } else {
        en
    }
}

/// Kept for compatibility with older call sites.
pub fn get_locale_direction_for(locale: &str) -> TextDirection {
    get_locale_direction(locale)
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InternationalizationProviderProps {
    /// BCP 47 language tag (e.g. `"en"`, `"en-US"`, `"zh-CN"`, `"ar-SA"`).
    pub locale: Prop<SharedString>,
    /// Optional explicit text direction override. Derived from `locale` when omitted.
    pub dir: Prop<Option<TextDirection>>,
    /// Calendar system identifier (defaults to `"gregory"`).
    pub calendar: Prop<Option<SharedString>>,
    /// Locale-keyed message catalogs (`Record<locale, Record<key, string | { defaultMessage }>>`).
    pub messages: Prop<Option<JsonValue>>,
    /// Sparse per-locale overrides applied over messages and shipped catalogs.
    pub overrides: Prop<Option<JsonValue>>,
    /// Subtree rendered under this localization context.
    pub children: Prop<Children>,
}

/// Provides locale, writing direction, calendar, and message catalogs to descendant components.
#[component]
pub fn InternationalizationProvider(
    props: InternationalizationProviderProps,
    _cx: Scope<NoEvent>,
) -> impl IntoElement {
    let locale = computed(move || props.locale.get());
    let direction = computed(move || {
        props
            .dir
            .get()
            .unwrap_or_else(|| get_locale_direction(&props.locale.get()))
    });
    let calendar = computed(move || {
        props
            .calendar
            .get()
            .unwrap_or_else(|| SharedString::new_static("gregory"))
    });
    let messages = computed(move || props.messages.get());
    let overrides = computed(move || props.overrides.get());
    provide_context(I18nContext {
        locale,
        direction,
        calendar,
    });
    provide_context(TranslationContext {
        messages,
        overrides,
    });
    Children::from(props.children)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_direction_handles_rtl_languages_and_scripts() {
        assert_eq!(get_locale_direction("en"), TextDirection::Ltr);
        assert_eq!(get_locale_direction("en-US"), TextDirection::Ltr);
        assert_eq!(get_locale_direction("zh-Hans-CN"), TextDirection::Ltr);
        assert_eq!(get_locale_direction("ar"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("ar-SA"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("he-IL"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("fa-IR"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("ur-PK"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("ug"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("az-Arab"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("pa-Arab-PK"), TextDirection::Rtl);
        assert_eq!(get_locale_direction("ku-Latn"), TextDirection::Ltr);
        assert_eq!(get_locale_direction("ar-Latn"), TextDirection::Ltr);
        assert_eq!(get_locale_direction(""), TextDirection::Ltr);
    }

    #[test]
    fn shipped_french_catalog_resolves_selector_placeholder() {
        assert_eq!(
            shipped_translation("fr", "@astryx.selector.placeholder"),
            Some("Sélectionner…")
        );
        assert_eq!(
            shipped_translation("fr-FR", "@astryx.selector.placeholder"),
            Some("Sélectionner…")
        );
    }

    #[test]
    fn icu_apostrophe_unquoting_matches_upstream_rules() {
        assert_eq!(unquote_icu_no_values("Plain text"), "Plain text");
        assert_eq!(unquote_icu_no_values("Don''t save"), "Don't save");
        assert_eq!(unquote_icu_no_values("It's ok"), "It's ok");
        assert_eq!(unquote_icu_no_values("'{'x'}'"), "{x}");
        assert_eq!(unquote_icu_no_values("It''s '{'x'}'"), "It's {x}");
        assert_eq!(
            unquote_icu_no_values("'{n}' is ''quoted''"),
            "{n} is 'quoted'"
        );
        assert_eq!(
            unquote_icu_no_values("Can''t move {label}"),
            "Can''t move {label}"
        );
        assert_eq!(
            format_icu_message("'{n}' is ''quoted''", &[("n", "1")], "en", None),
            "{n} is 'quoted'"
        );
        assert_eq!(
            format_icu_message("{n, plural, other {'#' is #}}", &[("n", "2")], "en", None),
            "# is 2"
        );
    }

    #[test]
    fn shipped_catalogs_include_v0_7_35_keys() {
        assert_eq!(
            shipped_translation("en", "@astryx.codeDiff.showFullDiff"),
            Some("Show full diff")
        );
        assert_eq!(
            shipped_translation("zh-CN", "@astryx.codeDiff.showFullDiff"),
            Some("显示完整差异")
        );
        assert_eq!(
            shipped_translation("en", "@astryx.richTextEditor.linkPopover.openInNewTab"),
            Some("Open in new tab")
        );
        assert_eq!(
            shipped_translation("zh-CN", "@astryx.richTextEditor.linkPopover.openInNewTab"),
            Some("在新标签页中打开")
        );
        assert_eq!(
            shipped_translation("en", "@astryx.richTextEditor.selectionToolbar.label"),
            Some("Selected text")
        );
        assert_eq!(
            shipped_translation("zh-CN", "@astryx.richTextEditor.selectionToolbar.label"),
            Some("所选文本")
        );
        assert_eq!(
            shipped_translation("en", "@astryx.list.reorderNotMoved"),
            Some("Can't move {label}")
        );
    }
}
