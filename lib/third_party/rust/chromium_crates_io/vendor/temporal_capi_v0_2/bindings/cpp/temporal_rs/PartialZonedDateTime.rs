// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialZonedDateTime.hpp

use crate::lib::optional::optional_3;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{CapiPartialDate,
PartialDate};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::{CapiPartialTime,
PartialTime};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::{
    CapiTimeZone, TimeZone, TimeZoneOption,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
OptionStringView};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPartialZonedDateTime {
    pub date: CapiPartialDate,
    pub time: CapiPartialTime,
    pub offset: OptionStringView,
    pub timezone: TimeZoneOption,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialZonedDateTime {
    pub date: PartialDate,
    pub time: PartialTime,
    pub offset: optional_3<string_view>,
    pub timezone: optional_3<TimeZone>,
}

impl PartialZonedDateTime {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().date = PartialDate::new();
        self.m().time = PartialTime::new();
        self.m().offset = optional_3::<string_view>::new();
        self.m().timezone = optional_3::<TimeZone>::new();
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiPartialZonedDateTime {
        // .date =
        // .time =
        // .offset =
        // .timezone =
        CapiPartialZonedDateTime {
            date: self.date.as_ffi(),
            time: self.time.as_ffi(),
            offset: if self.offset.base.has_value_2() {
                OptionStringView {
                    ok: DiplomatStringView { data: self.offset.value_2().data(), len: self.offset.value_2().size() },
                    is_ok: true,
                }
            } else {
                OptionStringView { ok: DiplomatStringView { data: Ptr::null(), len: 0 }, is_ok: false }
            },
            timezone: if self.timezone.base.has_value_2() {
                TimeZoneOption { ok: self.timezone.value_2().as_ffi(), is_ok: true }
            } else {
                TimeZoneOption {
                    ok: CapiTimeZone { offset_minutes: 0, resolved_id: 0, normalized_id: 0, is_iana_id: false },
                    is_ok: false,
                }
            },
        }
    }
}
