// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.hpp

use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::experimental::redline::fast::scope::New;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::{AnyCalendarKind,
CapiAnyCalendarKind};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
OptionI32, OptionU8};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPartialDate {
    pub year: OptionI32,
    pub month: OptionU8,
    pub month_code: DiplomatStringView,
    pub day: OptionU8,
    pub era: DiplomatStringView,
    pub era_year: OptionI32,
    pub calendar: CapiAnyCalendarKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialDateOption {
    pub ok: CapiPartialDate,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialDate {
    pub year: optional<i32>,
    pub month: optional<u8>,
    pub month_code: basic_string_view<i8, CharTraitsI8>,
    pub day: optional<u8>,
    pub era: basic_string_view<i8, CharTraitsI8>,
    pub era_year: optional<i32>,
    pub calendar: AnyCalendarKind,
}

impl PartialDate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            year: optional::<i32>::new_2(),
            month: optional::<u8>::new_2(),
            month_code: basic_string_view::<i8, CharTraitsI8>::new(),
            day: optional::<u8>::new_2(),
            era: basic_string_view::<i8, CharTraitsI8>::new(),
            era_year: optional::<i32>::new_2(),
            calendar: AnyCalendarKind::new(),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        (*this).month_code = (*p1).month_code;
        (*this).day = (*p1).day;
        (*this).era = (*p1).era;
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
        this
    }
}

impl New for PartialDate {
    #[inline(always)]
    unsafe fn new() -> Self { PartialDate::new() }
}

impl AssignMove<*const PartialDate, (), ()> for PartialDate {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { PartialDate::assign(this, p1) }
}

impl PartialDate {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiPartialDate {
        // .year =
        // .month =
        // .month_code =
        // .day =
        // .era =
        // .era_year =
        // .calendar =
        CapiPartialDate {
            year: if (*this).year.base.base.base.base.base.has_value() {
                OptionI32 { ok: *optional::<i32>::value(&raw const (*this).year), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            month: if (*this).month.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value(&raw const (*this).month), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            month_code: DiplomatStringView { data: (*this).month_code.data(), len: (*this).month_code.size() },
            day: if (*this).day.base.base.base.base.base.has_value() {
                OptionU8 { ok: *optional::<u8>::value(&raw const (*this).day), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            era: DiplomatStringView { data: (*this).era.data(), len: (*this).era.size() },
            era_year: if (*this).era_year.base.base.base.base.base.has_value() {
                OptionI32 { ok: *optional::<i32>::value(&raw const (*this).era_year), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            calendar: (*this).calendar.as_ffi(),
        }
    }
}
