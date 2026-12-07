/// Hygienic declarative macro generating repetitive `From<u8>` / `From<u16>` / `From<u32>` impls
/// where a single generic impl would conflict with blanket `From<T> for T`.
#[derive(Debug, PartialEq, Eq)]
pub struct Wrapper(pub u64);

macro_rules! impl_from_unsigned {
    ($($src:ty),+ $(,)?) => {
        $(
            impl From<$src> for Wrapper {
                fn from(value: $src) -> Self {
                    Self(u64::from(value))
                }
            }
        )+
    };
}

impl_from_unsigned!(u8, u16, u32);

/// Small expression macro parenthesizing `$val` to preserve operator precedence.
macro_rules! checked_double {
    ($val:expr) => {
        ($val).checked_mul(2)
    };
}

pub fn double_sum(a: u32, b: u32) -> Option<u32> {
    checked_double!(a + b)
}
