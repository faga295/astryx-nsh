//! Numeric collation for QuickJS on Apple platforms, using the system ICU library.
use std::{ffi::CString, ptr::NonNull};

#[repr(C)]
struct UCollator {
    _opaque: [u8; 0],
}

#[link(name = "icucore")]
unsafe extern "C" {
    fn ucol_open(locale: *const std::ffi::c_char, error: *mut i32) -> *mut UCollator;
    fn ucol_close(coll: *mut UCollator);
    fn ucol_setAttribute(coll: *mut UCollator, attribute: i32, value: i32, error: *mut i32);
    fn ucol_getSortKey(
        coll: *const UCollator,
        text: *const u16,
        length: i32,
        result: *mut u8,
        capacity: i32,
    ) -> i32;
}

struct Collator(NonNull<UCollator>);
impl Drop for Collator {
    fn drop(&mut self) {
        unsafe { ucol_close(self.0.as_ptr()) }
    }
}

impl Collator {
    fn numeric(locale: &str) -> Option<Self> {
        let locale = CString::new(locale).ok()?;
        let mut error = 0;
        // ucol_open copies the locale and returns an owned collator.
        let coll = Self(NonNull::new(unsafe {
            ucol_open(locale.as_ptr(), &mut error)
        })?);
        const NORMALIZATION_MODE: i32 = 4;
        const NUMERIC_COLLATION: i32 = 7;
        const ON: i32 = 17;
        unsafe {
            ucol_setAttribute(coll.0.as_ptr(), NORMALIZATION_MODE, ON, &mut error);
            ucol_setAttribute(coll.0.as_ptr(), NUMERIC_COLLATION, ON, &mut error);
        }
        // Negative ICU status codes describe successful fallback, e.g. sv-SE to sv.
        (error <= 0).then_some(coll)
    }

    fn key(&self, value: &str) -> Option<Vec<u8>> {
        let utf16: Vec<_> = value.encode_utf16().collect();
        let len = i32::try_from(utf16.len()).ok()?;
        // Passing zero capacity asks ICU for the full key length, including its terminator.
        let write = |buffer: &mut [u8]| unsafe {
            ucol_getSortKey(
                self.0.as_ptr(),
                utf16.as_ptr(),
                len,
                buffer.as_mut_ptr(),
                buffer.len() as i32,
            )
        };
        let size = write(&mut []);
        if size <= 0 {
            return None;
        }
        let mut key = vec![0; size as usize];
        (write(&mut key) == size).then_some(key)
    }
}

pub(super) fn ranks(locale: &str, values: &[String]) -> Option<Vec<u32>> {
    let collator = Collator::numeric(locale)?;
    let keys = values
        .iter()
        .map(|value| collator.key(value))
        .collect::<Option<Vec<_>>>()?;
    let mut order: Vec<_> = (0..keys.len()).collect();
    order.sort_unstable_by(|&a, &b| keys[a].cmp(&keys[b]));
    // Equal keys need the same rank so a later sort column can break the tie.
    let mut ranks = vec![0; order.len()];
    for pair in order.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        ranks[b] = ranks[a] + u32::from(keys[a] != keys[b]);
    }
    Some(ranks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_collation_keeps_equivalent_strings_tied_for_secondary_keys() {
        let values = ["z", "ä", "a\u{0308}", "file10", "file2", "file02"].map(String::from);
        assert_eq!(ranks("de-DE", &values).unwrap(), [3, 0, 0, 2, 1, 1]);
        assert_eq!(ranks("sv-SE", &values).unwrap(), [2, 3, 3, 1, 0, 0]);
        let widths = ["Ａ", "A"].map(String::from);
        assert_eq!(ranks("en-US", &widths).unwrap(), [1, 0]);
        assert_eq!(ranks("ja", &widths).unwrap(), [0, 0]);
    }
}
