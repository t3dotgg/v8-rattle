// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RelativeTo.hpp

use crate::opaque::{PlainDate, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_RelativeTo {
    pub date: *const PlainDate,
    pub zoned: *const ZonedDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_RelativeTo {
    pub date: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate,
    pub zoned: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime,
}

impl temporal_rs_RelativeTo {
    #[inline]
    pub unsafe fn AsFFI(self) -> capi_RelativeTo {
        // .date =
        // .zoned =
        capi_RelativeTo {
            date: if !self.date.is_null() {
                crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::AsFFI(self.date)
            } else {
                std::ptr::null::<PlainDate>()
            },
            zoned: if !self.zoned.is_null() {
                crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::AsFFI(self.zoned)
            } else {
                std::ptr::null::<ZonedDateTime>()
            },
        }
    }
}
