// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Precision.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::optional_2;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU8;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPrecision {
    pub is_minute: bool,
    pub precision: OptionU8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Precision {
    pub is_minute: bool,
    pub precision: optional_2<u8>,
}

impl Precision {
    #[inline]
    pub unsafe fn new() -> Self { Self { is_minute: false, precision: optional_2::new() } }
}

rt::forward!(Precision as New: new() -> Self = Self::new);

impl Precision {
    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiPrecision {
        // .is_minute =
        // .precision =
        CapiPrecision {
            is_minute: self.is_minute,
            precision: if self.precision.has_value() {
                OptionU8 { ok: *self.precision.value(), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
        }
    }
}
