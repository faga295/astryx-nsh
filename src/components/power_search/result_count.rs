use super::*;
use crate::components::announcements::{self, Announcements};

// English and Chinese both group digits in threes and use a decimal point.
fn number_text(n: f64) -> String {
    if !n.is_finite() {
        return if n.is_nan() {
            "NaN"
        } else if n.is_sign_negative() {
            "-∞"
        } else {
            "∞"
        }
        .into();
    }
    // JSON supplies the same shortest decimal as JavaScript, including ties.
    let decimal = serde_json::Number::from_f64(n.abs())
        .expect("finite number")
        .to_string();
    let mut digits = match decimal.split_once('e') {
        Some((mantissa, exponent)) => {
            let power = exponent.parse::<i32>().expect("JSON exponent");
            let significant = mantissa.replace('.', "");
            if power < 0 {
                format!("0.{}{}", "0".repeat((-power - 1) as usize), significant)
            } else {
                format!("{significant:0<width$}", width = power as usize + 1)
            }
        }
        None => decimal.strip_suffix(".0").unwrap_or(&decimal).to_owned(),
    };
    if let Some((_, fraction)) = digits.split_once('.')
        && fraction.len() > 3
    {
        // Intl.NumberFormat defaults to at most three fractional digits. Round the
        // decimal representation so decimal ties round away from zero.
        let end = digits.len() - fraction.len() + 3;
        let up = digits.as_bytes()[end] >= b'5';
        let thousandths = digits[..end]
            .replace('.', "")
            .parse::<u64>()
            .expect("a finite f64 with four fractional digits fits in thousandths");
        let rounded = thousandths + u64::from(up);
        digits = format!("{}.{:03}", rounded / 1000, rounded % 1000)
            .trim_end_matches('0')
            .trim_end_matches('.')
            .to_owned();
    }
    let (whole, fraction) = digits.split_once('.').unwrap_or((&digits, ""));
    let mut result = String::new();
    if n.is_sign_negative() {
        result.push('-');
    }
    for (index, digit) in whole.char_indices() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            result.push(',');
        }
        result.push(digit);
    }
    if !fraction.is_empty() {
        result.push('.');
        result.push_str(fraction);
    }
    result
}

/// The count follows the foremost filter pane until focus returns to the field.
#[derive(Clone, Copy)]
pub(super) struct ResultCount {
    pub content: Memo<Option<NodeContent>>,
    pub sheet: Signal<Option<Memo<Option<Announcements>>>>,
    pub returning: Signal<bool>,
}

impl ResultCount {
    pub fn new(value: Prop<Option<NodeContent>>, sheet_open: Signal<bool>) -> Self {
        let content = computed(move || {
            value.get().map(|value| match value {
                NodeContent::Number(n) => {
                    let number = number_text(n);
                    let suffix = local(
                        if number.trim_start_matches('-') == "1" {
                            " result"
                        } else {
                            " results"
                        },
                        " 个结果",
                    );
                    NodeContent::from(format!("{number}{suffix}"))
                }
                other => other,
            })
        });
        let words = computed(move || {
            content.with(|content| match content {
                Some(NodeContent::Text(text)) => Some(text.clone()),
                _ => None,
            })
        });
        let count = Self {
            content,
            sheet: signal(None),
            returning: signal(false),
        };
        let previous = stored(words.get_untracked());
        let pending = stored(None::<SharedString>);
        let announce = announcements::polite();
        effect(move || {
            let current = words.get();
            if previous.replace(current.clone()) != current && current.is_some() {
                pending.replace(current);
            }
            if count.returning.get() {
                return;
            }
            let panel = if sheet_open.get() {
                let Some(channel) = count.sheet.get().and_then(|sheet| sheet.get()) else {
                    return;
                };
                Some(channel)
            } else {
                None
            };
            if let Some(message) = pending.replace(None).filter(|s| !s.is_empty()) {
                if let Some(channel) = panel {
                    channel.say(message.to_string());
                } else {
                    announce(message.to_string());
                }
            }
        });
        count
    }
}

#[cfg(test)]
mod tests {
    use super::number_text;

    #[test]
    fn result_numbers_follow_the_supported_locales() {
        for (value, expected) in [
            (0., "0"),
            (-0., "-0"),
            (1234., "1,234"),
            (-1234567.89, "-1,234,567.89"),
            (0.00049, "0"),
            (-0.0005, "-0.001"),
            (999.9995, "1,000"),
            (1234.56789, "1,234.568"),
            (100000000000000.125, "100,000,000,000,000.12"),
            (1e20, "100,000,000,000,000,000,000"),
        ] {
            assert_eq!(number_text(value), expected);
        }
    }
}
