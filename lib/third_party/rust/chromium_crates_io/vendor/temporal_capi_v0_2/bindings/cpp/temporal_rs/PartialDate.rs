// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.hpp

use crate::lib::__optional::optional::optional_i32;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::{capi_AnyCalendarKind,
temporal_rs_AnyCalendarKind};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
OptionI32, OptionU8};
use crate::src::copies::lib::__optional::optional::optional_u8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_PartialDate {
    pub year: OptionI32,
    pub month: OptionU8,
    pub month_code: DiplomatStringView,
    pub day: OptionU8,
    pub era: DiplomatStringView,
    pub era_year: OptionI32,
    pub calendar: capi_AnyCalendarKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialDate_option {
    pub ok: capi_PartialDate,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PartialDate {
    pub year: optional_i32,
    pub month: optional_u8,
    pub month_code: string_view,
    pub day: optional_u8,
    pub era: string_view,
    pub era_year: optional_i32,
    pub calendar: temporal_rs_AnyCalendarKind,
}

impl temporal_rs_PartialDate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            year: optional_i32::__Cr_new_c1160(),
            month: optional_u8::new(),
            month_code: string_view::__Cr_new_41bb1(),
            day: optional_u8::new(),
            era: string_view::__Cr_new_41bb1(),
            era_year: optional_i32::__Cr_new_c1160(),
            calendar: temporal_rs_AnyCalendarKind::new(),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        (*this).month_code = (*p1).month_code;
        (*this).day = (*p1).day;
        (*this).era = (*p1).era;
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
        this
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialDate {
        capi_PartialDate {
            year: if (*this).year.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                OptionI32 { ok: *optional_i32::value_const(&raw const (*this).year), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            month: if (*this).month.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value_const(&raw const (*this).month), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            month_code: DiplomatStringView {
                data: (*this).month_code.__Cr_data_const_6cc5d(),
                len: (*this).month_code.__Cr_size_const_ed89c(),
            },
            day: if (*this).day.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional_u8::value_const(&raw const (*this).day), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            era: DiplomatStringView {
                data: (*this).era.__Cr_data_const_6cc5d(),
                len: (*this).era.__Cr_size_const_ed89c(),
            },
            era_year: if (*this).era_year.base.base.base.base.base.__Cr_has_value_const_aec2f() {
                OptionI32 { ok: *optional_i32::value_const(&raw const (*this).era_year), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            calendar: (*this).calendar.AsFFI(),
        }
    }
}
