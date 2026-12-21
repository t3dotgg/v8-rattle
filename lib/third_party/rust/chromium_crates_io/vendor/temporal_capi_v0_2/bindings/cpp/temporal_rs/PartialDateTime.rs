// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDateTime.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/PartialDateTime.hpp

use crate::include::v8_maybe::New;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::{CapiPartialDate,
PartialDate};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::{CapiPartialTime,
PartialTime};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().date = other.date;
        self.m().time = other.time;
        self.p()
    }
}

rt::forward!(PartialDateTime as New: new() -> Self = Self::new);

impl PartialDateTime {
    #[inline]
    pub unsafe fn as_ffi(&self) -> CapiPartialDateTime {
        // .date =
        // .time =
        CapiPartialDateTime { date: self.date.as_ffi(), time: self.time.as_ffi() }
    }
}
