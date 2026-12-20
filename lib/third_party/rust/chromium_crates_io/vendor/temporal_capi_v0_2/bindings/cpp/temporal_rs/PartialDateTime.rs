// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDateTime.hpp

use crate::experimental::fuzztests::modules_fuzztest::AssignMove;
use crate::experimental::redline::fast::scope::New;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{CapiPartialDate,
PartialDate};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::{CapiPartialTime,
PartialTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiPartialDateTime {
    pub date: CapiPartialDate,
    pub time: CapiPartialTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PartialDateTime {
    pub date: PartialDate,
    pub time: PartialTime,
}

impl PartialDateTime {
    #[inline]
    pub unsafe fn new() -> Self { Self { date: PartialDate::new(), time: PartialTime::new() } }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).date = (*p1).date;
        (*this).time = (*p1).time;
        this
    }
}

impl New for PartialDateTime {
    #[inline(always)]
    unsafe fn new() -> Self { PartialDateTime::new() }
}

impl AssignMove<*const PartialDateTime, (), ()> for PartialDateTime {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { PartialDateTime::assign(this, p1) }
}

impl PartialDateTime {
    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiPartialDateTime {
        // .date =
        // .time =
        CapiPartialDateTime {
            date: PartialDate::as_ffi(&raw const (*this).date),
            time: PartialTime::as_ffi(&raw const (*this).time),
        }
    }
}
