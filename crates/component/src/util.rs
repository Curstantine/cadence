use std::cmp::Ordering;
use std::sync::atomic::{AtomicU32, Ordering as AtomicOrdering};

/// Thread-safe, lock-free scroll offset tracking using an atomic bit representation of `f32`.
/// Allows view components to record scroll positions inside `on_scroll` callbacks
/// without emitting messages that trigger application updates and re-renders.
#[derive(Debug, Default)]
pub struct ScrollOffset(AtomicU32);

impl ScrollOffset {
    pub const fn new(offset: f32) -> Self {
        Self(AtomicU32::new(offset.to_bits()))
    }

    pub fn get(&self) -> f32 {
        f32::from_bits(self.0.load(AtomicOrdering::Relaxed))
    }

    pub fn set(&self, offset: f32) {
        self.0.store(offset.to_bits(), AtomicOrdering::Relaxed);
    }
}

impl Clone for ScrollOffset {
    fn clone(&self) -> Self {
        Self::new(self.get())
    }
}

impl PartialEq for ScrollOffset {
    fn eq(&self, other: &Self) -> bool {
        self.get() == other.get()
    }
}

/// Computes a clamped dimension for a collapsible element given `available` space,
/// subtracting `reserved` space and returning `None` if the remainder is below `min`.
pub fn collapsible_size(available: f32, reserved: f32, min: f32, max: f32) -> Option<f32> {
    let remaining = available - reserved;
    (remaining >= min).then(|| remaining.min(max))
}

/// Fast ASCII-prefix case-insensitive comparison with Unicode fallback on non-ASCII bytes.
#[inline]
pub fn cmp_case_insensitive_fast(a: &str, b: &str) -> Ordering {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let min_len = a_bytes.len().min(b_bytes.len());
    let mut i = 0;
    while i < min_len {
        let ba = a_bytes[i];
        let bb = b_bytes[i];
        if ba >= 0x80 || bb >= 0x80 {
            return a[i..]
                .chars()
                .flat_map(char::to_lowercase)
                .cmp(b[i..].chars().flat_map(char::to_lowercase));
        }
        let ca = ba.to_ascii_lowercase();
        let cb = bb.to_ascii_lowercase();
        if ca != cb {
            return ca.cmp(&cb);
        }
        i += 1;
    }
    if i < a_bytes.len() && a_bytes[i] >= 0x80 || i < b_bytes.len() && b_bytes[i] >= 0x80 {
        return a[i..]
            .chars()
            .flat_map(char::to_lowercase)
            .cmp(b[i..].chars().flat_map(char::to_lowercase));
    }
    a_bytes.len().cmp(&b_bytes.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collapsible_size_scales_and_hides() {
        let reserved = 376.0;
        let min = 120.0;
        let max = 340.0;

        assert_eq!(collapsible_size(800.0, reserved, min, max), Some(max));
        assert_eq!(
            collapsible_size(reserved + max, reserved, min, max),
            Some(max)
        );
        assert_eq!(collapsible_size(600.0, reserved, min, max), Some(224.0));
        assert_eq!(collapsible_size(500.0, reserved, min, max), Some(124.0));
        assert_eq!(
            collapsible_size(reserved + min, reserved, min, max),
            Some(min)
        );
        assert_eq!(
            collapsible_size(reserved + min - 1.0, reserved, min, max),
            None
        );
        assert_eq!(collapsible_size(250.0, reserved, min, max), None);
    }

    #[test]
    fn test_scroll_offset_atomic_roundtrip() {
        let offset = ScrollOffset::new(12.5);
        assert_eq!(offset.get(), 12.5);
        offset.set(240.0);
        assert_eq!(offset.get(), 240.0);
        assert_eq!(offset.clone(), offset);
    }

    #[test]
    fn test_cmp_case_insensitive_fast() {
        assert_eq!(cmp_case_insensitive_fast("Alpha", "alpha"), Ordering::Equal);
        assert_eq!(cmp_case_insensitive_fast("alpha", "Beta"), Ordering::Less);
        assert_eq!(cmp_case_insensitive_fast("Über", "über"), Ordering::Equal);
    }
}
