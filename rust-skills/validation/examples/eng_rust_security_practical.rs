/// Allocates a bounded buffer safely from an untrusted requested capacity.
pub fn allocate_bounded_buffer(requested: usize, max_allowed: usize) -> Result<Vec<u8>, &'static str> {
    if requested > max_allowed {
        return Err("requested buffer exceeds maximum allowed size");
    }
    Ok(Vec::with_capacity(requested))
}
