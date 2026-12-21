// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ToStringRoundingOptions.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ToStringRoundingOptions.hpp

use crate::lib::optional::optional_3;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::{
    CapiPrecision, Precision,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::{RoundingMode,
RoundingModeOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitOption,
};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiToStringRoundingOptions {
    pub precision: CapiPrecision,
    pub smallest_unit: UnitOption,
    pub rounding_mode: RoundingModeOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringRoundingOptions {
    pub precision: Precision,
    pub smallest_unit: optional_3<Unit>,
    pub rounding_mode: optional_3<RoundingMode>,
}

impl ToStringRoundingOptions {
    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiToStringRoundingOptions {
        // .precision =
        // .smallest_unit =
        // .rounding_mode =
        CapiToStringRoundingOptions {
            precision: self.precision.as_ffi(),
            smallest_unit: if self.smallest_unit.base.has_value() {
                UnitOption { ok: self.smallest_unit.value().as_ffi(), is_ok: true }
            } else {
                UnitOption { ok: 0, is_ok: false }
            },
            rounding_mode: if self.rounding_mode.base.has_value() {
                RoundingModeOption { ok: self.rounding_mode.value().as_ffi(), is_ok: true }
            } else {
                RoundingModeOption { ok: 0, is_ok: false }
            },
        }
    }
}
