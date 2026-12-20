// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/I128Nanoseconds.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/I128Nanoseconds.hpp

use crate::imports::temporal_rs_I128Nanoseconds_is_valid;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_I128Nanoseconds {
    pub high: usize,
    pub low: usize,
}

/// *
/// For portability, we use two u64s instead of an i128.
/// The high bit of the u64 is the sign.
/// This cannot represent i128::MIN, and has a -0, but those are largely
/// irrelevant for this purpose.
///
/// This could potentially instead be a bit-by-bit split, or something else
#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_I128Nanoseconds {
    pub high: usize,
    pub low: usize,
}

impl temporal_rs_I128Nanoseconds {
    #[inline]
    pub unsafe fn is_valid(self) -> bool {
        let result = temporal_rs_I128Nanoseconds_is_valid(self.AsFFI());
        result
    }

    #[inline]
    pub unsafe fn AsFFI(self) -> capi_I128Nanoseconds {
        // .high =
        // .low =
        capi_I128Nanoseconds { high: self.high, low: self.low }
    }

    #[inline]
    pub unsafe fn FromFFI(c_struct: capi_I128Nanoseconds) -> Self {
        // .high =
        // .low =
        Self { high: c_struct.high, low: c_struct.low }
    }
}
