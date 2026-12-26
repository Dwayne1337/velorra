//! Common byte selection rules for single-line and multiline editors.
use std::ops::Range;

pub(crate) fn clamp_range(text: &str, range: Range<usize>) -> Range<usize> {
    let a = text.floor_char_boundary(range.start);
    let b = text.floor_char_boundary(range.end);
    a.min(b)..a.max(b)
}

pub(crate) fn offset_to_utf16(text: &str, byte: usize) -> usize {
    text[..text.floor_char_boundary(byte)].encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_and_orders_byte_selections() {
        let text = "a🦀é";
        assert_eq!(clamp_range(text, 3..6), 1..5);
        assert_eq!(clamp_range(text, Range { start: 99, end: 2 }), 1..7);
        assert_eq!(clamp_range("", 1..usize::MAX), 0..0);
    }

    #[test]
    fn ime_offsets_count_surrogate_pairs_and_floor_partial_bytes() {
        let text = "a🦀é";
        for (byte, offset) in [(0, 0), (1, 1), (4, 1), (5, 3), (6, 3), (7, 4), (99, 4)] {
            assert_eq!(offset_to_utf16(text, byte), offset);
        }
    }
}
