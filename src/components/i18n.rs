//! Internationalization context, locale direction detection, and provider.
use nsh_core::prelude::*;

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
    #[allow(dead_code)]
    pub calendar: Memo<SharedString>,
}

/// Scripts written right-to-left in Unicode / CLDR.
const RTL_SCRIPTS: &[&str] = &[
    "adlm", "arab", "armi", "avst", "chrs", "cprt", "elym", "gara", "hatr", "hebr", "hung",
    "khar", "lydi", "mand", "mani", "mend", "merc", "mero", "narb", "nbat", "nkoo", "orkh",
    "ougr", "palm", "phli", "phlp", "phnx", "prti", "rohg", "samr", "sarb", "sidt", "sogd",
    "sogo", "syrc", "thaa", "yezi",
];

/// Primary language subtags whose default script is right-to-left.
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

    // An explicit 4-letter ISO 15924 script subtag takes precedence over the language default.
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

/// Active locale from the nearest `InternationalizationProvider`, falling back to platform locale.
pub(crate) fn current_locale() -> SharedString {
    use_context::<I18nContext>()
        .map(|ctx| ctx.locale.get())
        .unwrap_or_else(|| SharedString::from(nsh_core::element::locale().to_string()))
}

/// Active direction from the nearest `InternationalizationProvider`, if any.
#[allow(dead_code)]
pub(crate) fn current_direction() -> Option<TextDirection> {
    use_context::<I18nContext>().map(|ctx| ctx.direction.get())
}

#[derive(Debug, Clone, PartialEq, Props)]
pub struct InternationalizationProviderProps {
    /// BCP 47 language tag (e.g. `"en"`, `"en-US"`, `"zh-CN"`, `"ar-SA"`).
    pub locale: Prop<SharedString>,
    /// Optional explicit text direction override. Derived from `locale` when omitted.
    pub dir: Prop<Option<TextDirection>>,
    /// Calendar system identifier (defaults to `"gregory"`).
    pub calendar: Prop<Option<SharedString>>,
    /// Subtree rendered under this localization context.
    pub children: Prop<Children>,
}

/// Provides locale, writing direction, and calendar context to descendant components.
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
    provide_context(I18nContext {
        locale,
        direction,
        calendar,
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
}
