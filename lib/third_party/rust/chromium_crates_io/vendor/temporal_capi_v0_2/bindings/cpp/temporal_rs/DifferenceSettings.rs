// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DifferenceSettings.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DifferenceSettings.hpp

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::{RoundingMode_option,
temporal_rs_RoundingMode};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit_option, temporal_rs_Unit,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_DifferenceSettings {
    pub largest_unit: Unit_option,
    pub smallest_unit: Unit_option,
    pub rounding_mode: RoundingMode_option,
    pub increment: OptionU32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_DifferenceSettings {
    pub largest_unit: __Cr_optional_15d95<temporal_rs_Unit>,
    pub smallest_unit: __Cr_optional_15d95<temporal_rs_Unit>,
    pub rounding_mode: __Cr_optional_15d95<temporal_rs_RoundingMode>,
    pub increment: __Cr_optional_15d95<u32>,
}

impl temporal_rs_DifferenceSettings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            largest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043(),
            smallest_unit: __Cr_optional_15d95::<temporal_rs_Unit>::__Cr_new_0c043(),
            rounding_mode: __Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_new_0c043(),
            increment: __Cr_optional_15d95::<u32>::__Cr_new_dfa05(),
        }
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_DifferenceSettings {
        // .largest_unit =
        // .smallest_unit =
        // .rounding_mode =
        // .increment =
        capi_DifferenceSettings {
            largest_unit: if (*this).largest_unit.base.base.base.base.base.__Cr_has_value_const_bef97() {
                Unit_option {
                    ok: (*__Cr_optional_15d95::<temporal_rs_Unit>::__Cr_value_const_f94f7(
                        &raw const (*this).largest_unit,
                    ))
                    .AsFFI(),
                    is_ok: true,
                }
            } else {
                Unit_option { ok: 0, is_ok: false }
            },
            smallest_unit: if (*this).smallest_unit.base.base.base.base.base.__Cr_has_value_const_bef97() {
                Unit_option {
                    ok: (*__Cr_optional_15d95::<temporal_rs_Unit>::__Cr_value_const_f94f7(
                        &raw const (*this).smallest_unit,
                    ))
                    .AsFFI(),
                    is_ok: true,
                }
            } else {
                Unit_option { ok: 0, is_ok: false }
            },
            rounding_mode: if (*this).rounding_mode.base.base.base.base.base.__Cr_has_value_const_bef97() {
                RoundingMode_option {
                    ok: (*__Cr_optional_15d95::<temporal_rs_RoundingMode>::__Cr_value_const_f94f7(
                        &raw const (*this).rounding_mode,
                    ))
                    .AsFFI(),
                    is_ok: true,
                }
            } else {
                RoundingMode_option { ok: 0, is_ok: false }
            },
            increment: if (*this).increment.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU32 {
                    ok: *__Cr_optional_15d95::<u32>::__Cr_value_const_f94f7(&raw const (*this).increment),
                    is_ok: true,
                }
            } else {
                OptionU32 { ok: 0, is_ok: false }
            },
        }
    }
}
