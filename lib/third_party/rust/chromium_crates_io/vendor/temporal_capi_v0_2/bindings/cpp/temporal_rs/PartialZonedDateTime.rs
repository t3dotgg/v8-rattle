// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialZonedDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialZonedDateTime.hpp

use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __optional_storage_base_TimeZone, __optional_storage_base_string_view, optional_string_view,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{capi_PartialDate,
temporal_rs_PartialDate};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::{capi_PartialTime,
temporal_rs_PartialTime};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::{
    TimeZone_option, capi_TimeZone, temporal_rs_TimeZone,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
OptionStringView};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_PartialZonedDateTime {
    pub date: capi_PartialDate,
    pub time: capi_PartialTime,
    pub offset: OptionStringView,
    pub timezone: TimeZone_option,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PartialZonedDateTime {
    pub date: temporal_rs_PartialDate,
    pub time: temporal_rs_PartialTime,
    pub offset: optional_string_view,
    pub timezone: __Cr_optional_15d95<temporal_rs_TimeZone>,
}

impl temporal_rs_PartialZonedDateTime {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).date = temporal_rs_PartialDate::new();
        (*this).time = temporal_rs_PartialTime::new();
        (*this).offset = optional_string_view::__Cr_new_0c043();
        (*this).timezone = __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_new_0c043();
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialZonedDateTime {
        // .date =
        // .time =
        // .offset =
        // .timezone =
        capi_PartialZonedDateTime {
            date: temporal_rs_PartialDate::AsFFI(&raw const (*this).date),
            time: temporal_rs_PartialTime::AsFFI(&raw const (*this).time),
            offset: if __optional_storage_base_string_view::__Cr_has_value_const_8f61d(
                &raw const (*this).offset.base.base.base.base.base,
            ) {
                OptionStringView {
                    ok: DiplomatStringView {
                        data: (*optional_string_view::__Cr_value_const_80a6b(&raw const (*this).offset)).data(),
                        len: (*optional_string_view::__Cr_value_const_80a6b(&raw const (*this).offset)).size(),
                    },
                    is_ok: true,
                }
            } else {
                OptionStringView { ok: DiplomatStringView { data: std::ptr::null::<i8>(), len: 0 }, is_ok: false }
            },
            timezone: if __optional_storage_base_TimeZone::__Cr_has_value_const_8f61d(
                &raw const (*this).timezone.base.base.base.base.base,
            ) {
                TimeZone_option {
                    ok: temporal_rs_TimeZone::AsFFI(
                        __Cr_optional_15d95::<temporal_rs_TimeZone>::__Cr_value_const_80a6b(
                            &raw const (*this).timezone,
                        ),
                    ),
                    is_ok: true,
                }
            } else {
                TimeZone_option {
                    ok: capi_TimeZone { offset_minutes: 0, resolved_id: 0, normalized_id: 0, is_iana_id: false },
                    is_ok: false,
                }
            },
        }
    }
}
