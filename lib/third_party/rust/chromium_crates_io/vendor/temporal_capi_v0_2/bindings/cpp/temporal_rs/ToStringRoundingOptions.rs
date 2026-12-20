// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ToStringRoundingOptions.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ToStringRoundingOptions.hpp

use crate::lib::optional::optional;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::{
    CapiPrecision, Precision,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::{RoundingMode,
RoundingModeOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitOption,
};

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
    pub smallest_unit: optional<Unit>,
    pub rounding_mode: optional<RoundingMode>,
}

impl ToStringRoundingOptions {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiToStringRoundingOptions {
        // .precision =
        // .smallest_unit =
        // .rounding_mode =
        CapiToStringRoundingOptions {
            precision: Precision::as_ffi(&raw const (*this).precision),
            smallest_unit: if (*this).smallest_unit.base.base.base.base.base.has_value() {
                UnitOption { ok: (*optional::<Unit>::value(&raw const (*this).smallest_unit)).as_ffi(), is_ok: true }
            } else {
                UnitOption { ok: 0, is_ok: false }
            },
            rounding_mode: if (*this).rounding_mode.base.base.base.base.base.has_value() {
                RoundingModeOption {
                    ok: (*optional::<RoundingMode>::value(&raw const (*this).rounding_mode)).as_ffi(),
                    is_ok: true,
                }
            } else {
                RoundingModeOption { ok: 0, is_ok: false }
            },
        }
    }
}
