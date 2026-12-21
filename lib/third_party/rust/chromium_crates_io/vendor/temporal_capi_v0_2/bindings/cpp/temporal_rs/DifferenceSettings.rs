// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DifferenceSettings.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/DifferenceSettings.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::{RoundingMode,
RoundingModeOption};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::{
    Unit, UnitOption,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::OptionU32;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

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
    pub largest_unit: optional_3<Unit>,
    pub smallest_unit: optional_3<Unit>,
    pub rounding_mode: optional_3<RoundingMode>,
    pub increment: optional_2<u32>,
}

impl DifferenceSettings {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            largest_unit: optional_3::new(),
            smallest_unit: optional_3::new(),
            rounding_mode: optional_3::new(),
            increment: optional_2::new(),
        }
    }
}

rt::forward!(DifferenceSettings as New: new() -> Self = Self::new);

impl DifferenceSettings {
    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiDifferenceSettings {
        // .largest_unit =
        // .smallest_unit =
        // .rounding_mode =
        // .increment =
        CapiDifferenceSettings {
            largest_unit: if self.largest_unit.base.has_value() {
                UnitOption { ok: self.largest_unit.value().as_ffi(), is_ok: true }
            } else {
                UnitOption { ok: 0, is_ok: false }
            },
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
            increment: if self.increment.has_value() {
                OptionU32 { ok: *self.increment.value(), is_ok: true }
            } else {
                OptionU32 { ok: 0, is_ok: false }
            },
        }
    }
}
