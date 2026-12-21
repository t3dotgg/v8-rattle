// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDate.hpp

use crate::include::v8_maybe::New;
use crate::lib::optional::optional_2;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::{AnyCalendarKind,
CapiAnyCalendarKind};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
OptionI32, OptionU8};
use rt::{Place as _, Ptr, Text as _};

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
    pub year: optional_2<i32>,
    pub month: optional_2<u8>,
    pub month_code: string_view,
    pub day: optional_2<u8>,
    pub era: string_view,
    pub era_year: optional_2<i32>,
    pub calendar: AnyCalendarKind,
}

impl PartialDate {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            year: optional_2::new(),
            month: optional_2::new(),
            month_code: string_view::new(),
            day: optional_2::new(),
            era: string_view::new(),
            era_year: optional_2::new(),
            calendar: AnyCalendarKind::new(),
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().year = other.year;
        self.m().month = other.month;
        self.m().month_code = other.month_code;
        self.m().day = other.day;
        self.m().era = other.era;
        self.m().era_year = other.era_year;
        self.m().calendar = other.calendar;
        self.p()
    }
}

rt::forward!(PartialDate as New: new() -> Self = Self::new);

impl PartialDate {
    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiPartialDate {
        // .year =
        // .month =
        // .month_code =
        // .day =
        // .era =
        // .era_year =
        // .calendar =
        CapiPartialDate {
            year: if self.year.has_value() {
                OptionI32 { ok: *self.year.value(), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            month: if self.month.has_value() {
                OptionU8 { ok: *self.month.value(), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            month_code: DiplomatStringView { data: self.month_code.data(), len: self.month_code.size() },
            day: if self.day.has_value() {
                OptionU8 { ok: *self.day.value(), is_ok: true }
            } else {
                OptionU8 { ok: 0, is_ok: false }
            },
            era: DiplomatStringView { data: self.era.data(), len: self.era.size() },
            era_year: if self.era_year.has_value() {
                OptionI32 { ok: *self.era_year.value(), is_ok: true }
            } else {
                OptionI32 { ok: 0, is_ok: false }
            },
            calendar: self.calendar.as_ffi(),
        }
    }
}
