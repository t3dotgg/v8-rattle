// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ToStringRoundingOptions.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/ToStringRoundingOptions.hpp

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::{
    capi_Precision, temporal_rs_Precision,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::{RoundingMode_option,
temporal_rs_RoundingMode};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit_option, temporal_rs_Unit,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_ToStringRoundingOptions {
    pub precision: capi_Precision,
    pub smallest_unit: Unit_option,
    pub rounding_mode: RoundingMode_option,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_ToStringRoundingOptions {
    pub precision: temporal_rs_Precision,
    pub smallest_unit: __Cr_optional_15d95<temporal_rs_Unit>,
    pub rounding_mode: __Cr_optional_15d95<temporal_rs_RoundingMode>,
}

impl temporal_rs_ToStringRoundingOptions {
    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_ToStringRoundingOptions {
        // .precision =
        // .smallest_unit =
        // .rounding_mode =
        capi_ToStringRoundingOptions {
            precision: temporal_rs_Precision::AsFFI(&raw const (*this).precision),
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
        }
    }
}
