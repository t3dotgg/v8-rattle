// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialZonedDateTime.hpp

use std::ptr;
use crate::include::v8_maybe::Construct;
use crate::lib::optional::{__optional_storage_base, optional};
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
    pub offset: optional<string_view>,
    pub timezone: optional<TimeZone>,
}

impl PartialZonedDateTime {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).date = PartialDate::new();
        (*this).time = PartialTime::new();
        (*this).offset = optional::new();
        (*this).timezone = optional::new();
    }
}

rt::forward!(PartialZonedDateTime as Construct: construct(this: *mut Self) = Self::construct);

impl PartialZonedDateTime {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiPartialZonedDateTime {
        // .date =
        // .time =
        // .offset =
        // .timezone =
        CapiPartialZonedDateTime {
            date: PartialDate::as_ffi(&raw const (*this).date),
            time: PartialTime::as_ffi(&raw const (*this).time),
            offset: if __optional_storage_base::has_value_2(&raw const (*this).offset.base.base.base.base.base) {
                OptionStringView {
                    ok: DiplomatStringView {
                        data: (*optional::value_2(&raw const (*this).offset)).data(),
                        len: (*optional::value_2(&raw const (*this).offset)).size(),
                    },
                    is_ok: true,
                }
            } else {
                OptionStringView { ok: DiplomatStringView { data: ptr::null(), len: 0 }, is_ok: false }
            },
            timezone: if __optional_storage_base::has_value_2(&raw const (*this).timezone.base.base.base.base.base) {
                TimeZoneOption { ok: TimeZone::as_ffi(optional::value_2(&raw const (*this).timezone)), is_ok: true }
            } else {
                TimeZoneOption {
                    ok: CapiTimeZone { offset_minutes: 0, resolved_id: 0, normalized_id: 0, is_iana_id: false },
                    is_ok: false,
                }
            },
        }
    }
}
