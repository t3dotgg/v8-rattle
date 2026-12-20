// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.hpp

use crate::include::v8_maybe::{AssignMove, New};
use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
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
    pub month_code: string_view,
    pub day: optional<u8>,
    pub era: string_view,
    pub era_year: optional<i32>,
    pub calendar: AnyCalendarKind,
}

impl PartialDate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            year: optional::<i32>::new_2(),
            month: optional::<u8>::new_2(),
            month_code: string_view::new(),
            day: optional::<u8>::new_2(),
            era: string_view::new(),
            era_year: optional::<i32>::new_2(),
            calendar: AnyCalendarKind::new(),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).year = (*other).year;
        (*this).month = (*other).month;
        (*this).month_code = (*other).month_code;
        (*this).day = (*other).day;
        (*this).era = (*other).era;
        (*this).era_year = (*other).era_year;
        (*this).calendar = (*other).calendar;
        this
    }
}

rt::forward!(PartialDate as New: new() -> Self = Self::new);
rt::forward!(PartialDate as AssignMove<*const PartialDate, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);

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
