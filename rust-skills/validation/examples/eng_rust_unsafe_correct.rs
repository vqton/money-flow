/// Safe wrapper demonstrating minimal, well-documented `unsafe` usage only when needed,
/// contrasted with safe `std` primitives.
///
/// Splits a mutable slice into two disjoint mutable halves at `mid` using safe `std`.
pub fn split_safe<T>(slice: &mut [T], mid: usize) -> Option<(&mut [T], &mut [T])> {
    if mid <= slice.len() {
        Some(slice.split_at_mut(mid))
    } else {
        None
    }
}

/// Reads an aligned, non-null pointer safely after verifying invariants.
///
/// # Safety
///
/// - `ptr` must be non-null, properly aligned for `u32`, and point to an initialized `u32`.
/// - The pointee must not be mutated concurrently for the duration of this call.
pub unsafe fn read_u32_checked(ptr: *const u32) -> Option<u32> {
    if ptr.is_null() {
        return None;
    }
    // SAFETY: Caller guarantees `ptr` is aligned and points to an initialized `u32`,
    // and we just verified `ptr` is non-null.
    let val = unsafe { ptr.read() };
    Some(val)
}
