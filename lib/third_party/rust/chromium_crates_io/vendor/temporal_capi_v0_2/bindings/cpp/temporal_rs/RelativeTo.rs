// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RelativeTo.hpp

use crate::opaque::{PlainDate, ZonedDateTime};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiRelativeTo {
    pub date: Ptr<PlainDate>,
    pub zoned: Ptr<ZonedDateTime>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeTo {
    pub date: Ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>,
    pub zoned: Ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>,
}

impl RelativeTo {
    #[inline]
    pub unsafe fn as_ffi(self) -> CapiRelativeTo {
        // .date =
        // .zoned =
        CapiRelativeTo {
            date: if !self.date.is_null() { self.date.as_ffi() } else { Ptr::null() },
            zoned: if !self.zoned.is_null() { self.zoned.as_ffi() } else { Ptr::null() },
        }
    }
}
