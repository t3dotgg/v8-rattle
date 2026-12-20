// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DifferenceSettings.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DifferenceSettings.hpp

use crate::experimental::redline::fast::scope::New;
use crate::lib::optional::optional;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::{RoundingMode,
RoundingModeOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitOption,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiDifferenceSettings {
    pub largest_unit: UnitOption,
    pub smallest_unit: UnitOption,
    pub rounding_mode: RoundingModeOption,
    pub increment: OptionU32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DifferenceSettings {
    pub largest_unit: optional<Unit>,
    pub smallest_unit: optional<Unit>,
    pub rounding_mode: optional<RoundingMode>,
    pub increment: optional<u32>,
}

impl DifferenceSettings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            largest_unit: optional::<Unit>::new(),
            smallest_unit: optional::<Unit>::new(),
            rounding_mode: optional::<RoundingMode>::new(),
            increment: optional::<u32>::new_2(),
        }
    }
}

impl New for DifferenceSettings {
    #[inline(always)]
    unsafe fn new() -> Self { DifferenceSettings::new() }
}

impl DifferenceSettings {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiDifferenceSettings {
        // .largest_unit =
        // .smallest_unit =
        // .rounding_mode =
        // .increment =
        CapiDifferenceSettings {
            largest_unit: if (*this).largest_unit.base.base.base.base.base.has_value() {
                UnitOption { ok: (*optional::<Unit>::value(&raw const (*this).largest_unit)).as_ffi(), is_ok: true }
            } else {
                UnitOption { ok: 0, is_ok: false }
            },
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
            increment: if (*this).increment.base.base.base.base.base.has_value() {
                OptionU32 { ok: *optional::<u32>::value(&raw const (*this).increment), is_ok: true }
            } else {
                OptionU32 { ok: 0, is_ok: false }
            },
        }
    }
}
