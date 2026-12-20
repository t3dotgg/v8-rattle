// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDateTime.hpp

use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{capi_PartialDate,
temporal_rs_PartialDate};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::{capi_PartialTime,
temporal_rs_PartialTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_PartialDateTime {
    pub date: capi_PartialDate,
    pub time: capi_PartialTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_PartialDateTime {
    pub date: temporal_rs_PartialDate,
    pub time: temporal_rs_PartialTime,
}

impl temporal_rs_PartialDateTime {
    #[inline]
    pub unsafe fn new() -> Self { Self { date: temporal_rs_PartialDate::new(), time: temporal_rs_PartialTime::new() } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).date = (*p1).date;
        (*this).time = (*p1).time;
        this
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> capi_PartialDateTime {
        // .date =
        // .time =
        capi_PartialDateTime {
            date: temporal_rs_PartialDate::AsFFI(&raw const (*this).date),
            time: temporal_rs_PartialTime::AsFFI(&raw const (*this).time),
        }
    }
}
