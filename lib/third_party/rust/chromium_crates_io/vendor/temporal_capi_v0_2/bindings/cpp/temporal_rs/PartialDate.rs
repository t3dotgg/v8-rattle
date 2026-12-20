// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.hpp

use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::{capi_AnyCalendarKind,
temporal_rs_AnyCalendarKind};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
OptionI32, OptionU8};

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
    pub year: __Cr_optional_15d95<i32>,
    pub month: __Cr_optional_15d95<u8>,
    pub month_code: basic_string_view<i8, char_traits_i8>,
    pub day: __Cr_optional_15d95<u8>,
    pub era: basic_string_view<i8, char_traits_i8>,
    pub era_year: __Cr_optional_15d95<i32>,
    pub calendar: temporal_rs_AnyCalendarKind,
}

impl temporal_rs_PartialDate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            year: __Cr_optional_15d95::<i32>::__Cr_new_fc009(),
            month: __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            month_code: basic_string_view::<i8, char_traits_i8>::new(),
            day: __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            era: basic_string_view::<i8, char_traits_i8>::new(),
            era_year: __Cr_optional_15d95::<i32>::__Cr_new_fc009(),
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
        // .year =
        // .month =
        // .month_code =
        // .day =
        // .era =
        // .era_year =
        // .calendar =
        capi_PartialDate {
            year: if (*this).year.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI32 {
                    ok: *__Cr_optional_15d95::<i32>::__Cr_value_const_f94f7(&raw const (*this).year),
                    is_ok: true,
                }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            month: if (*this).month.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU8 {
                    ok: *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).month),
                    is_ok: true,
                }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            month_code: DiplomatStringView { data: (*this).month_code.data(), len: (*this).month_code.size() },
            day: if (*this).day.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionU8 { ok: *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const (*this).day), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            era: DiplomatStringView { data: (*this).era.data(), len: (*this).era.size() },
            era_year: if (*this).era_year.base.base.base.base.base.__Cr_has_value_const_bef97() {
                OptionI32 {
                    ok: *__Cr_optional_15d95::<i32>::__Cr_value_const_f94f7(&raw const (*this).era_year),
                    is_ok: true,
                }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            calendar: (*this).calendar.AsFFI(),
        }
    }
}
