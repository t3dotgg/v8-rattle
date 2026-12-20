// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RoundingOptions.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RoundingOptions.hpp

use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::RoundingMode_option;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit_option;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU32;
use crate::src::copies::lib::__optional::optional::{__Cr_optional_RoundingMode_e512e, optional_Unit, optional_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_RoundingOptions {
    pub largest_unit: Unit_option,
    pub smallest_unit: Unit_option,
    pub rounding_mode: RoundingMode_option,
    pub increment: OptionU32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_RoundingOptions {
    pub largest_unit: optional_Unit,
    pub smallest_unit: optional_Unit,
    pub rounding_mode: __Cr_optional_RoundingMode_e512e,
    pub increment: optional_u32,
}

impl temporal_rs_RoundingOptions {
    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_RoundingOptions {
        capi_RoundingOptions {
            largest_unit: if (*this).largest_unit.base.base.base.base.base.has_value() {
                Unit_option { ok: (*optional_Unit::value_const(&raw const (*this).largest_unit)).AsFFI(), is_ok: true }
            } else {
                Unit_option { ok: 0, is_ok: false }
            },
            smallest_unit: if (*this).smallest_unit.base.base.base.base.base.has_value() {
                Unit_option { ok: (*optional_Unit::value_const(&raw const (*this).smallest_unit)).AsFFI(), is_ok: true }
            } else {
                Unit_option { ok: 0, is_ok: false }
            },
            rounding_mode: if (*this).rounding_mode.base.base.base.base.base.has_value() {
                RoundingMode_option {
                    ok: (*__Cr_optional_RoundingMode_e512e::value_const(&raw const (*this).rounding_mode)).AsFFI(),
                    is_ok: true,
                }
            } else {
                RoundingMode_option { ok: 0, is_ok: false }
            },
            increment: if (*this).increment.base.base.base.base.base.has_value() {
                OptionU32 { ok: *optional_u32::value_const(&raw const (*this).increment), is_ok: true }
            } else {
                OptionU32 { ok: 0, is_ok: false }
            },
        }
    }
}
