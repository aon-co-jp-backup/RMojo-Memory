//! Shared with RMojo. Callers validate views before borrowing. No raw addresses.
#![forbid(unsafe_code)]
use std::ops::Range;

#[inline]
pub fn fill(dst: &mut [u8], value: u8) {
    dst.fill(value)
}

#[inline]
pub fn copy(dst: &mut [u8], src: &[u8]) -> bool {
    if dst.len() != src.len() {
        return false;
    }
    dst.copy_from_slice(src);
    true
}

#[inline]
pub fn move_bytes(bytes: &mut [u8], dst: usize, src: Range<usize>, allow_overlap: bool) -> bool {
    let Some(len) = src.end.checked_sub(src.start) else {
        return false;
    };
    let Some(end) = dst.checked_add(len) else {
        return false;
    };
    if src.end > bytes.len()
        || end > bytes.len()
        || (!allow_overlap && dst < src.end && src.start < end)
    {
        return false;
    }
    bytes.copy_within(src, dst);
    true
}

#[inline]
pub fn compare(a: &[u8], b: &[u8]) -> i64 {
    a.cmp(b) as i64
}
