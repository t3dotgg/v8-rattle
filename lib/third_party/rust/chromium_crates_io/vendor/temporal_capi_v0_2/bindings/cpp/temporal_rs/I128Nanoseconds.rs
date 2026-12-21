// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/I128Nanoseconds.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/I128Nanoseconds.hpp

use crate::imports::temporal_rs_i128_nanoseconds_is_valid;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiI128Nanoseconds {
    pub high: usize,
    pub low: usize,
}

/// For portability, we use two u64s instead of an i128.
/// The high bit of the u64 is the sign.
/// This cannot represent i128::MIN, and has a -0, but those are largely
/// irrelevant for this purpose.
///
/// This could potentially instead be a bit-by-bit split, or something else
#[repr(C)]
#[derive(Clone, Copy)]
pub struct I128Nanoseconds {
    pub high: usize,
    pub low: usize,
}

impl I128Nanoseconds {
    #[inline]
    pub unsafe fn is_valid(self) -> bool {
        let result = temporal_rs_i128_nanoseconds_is_valid(self.as_ffi());
        result
    }

    #[inline]
    pub unsafe fn as_ffi(self) -> CapiI128Nanoseconds {
        // .high =
        // .low =
        CapiI128Nanoseconds { high: self.high, low: self.low }
    }

    #[inline]
    pub unsafe fn from_ffi(c_struct: CapiI128Nanoseconds) -> Self {
        // .high =
        // .low =
        Self { high: c_struct.high, low: c_struct.low }
    }
}
