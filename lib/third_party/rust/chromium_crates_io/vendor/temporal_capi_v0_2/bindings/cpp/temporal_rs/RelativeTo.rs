// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/RelativeTo.hpp

use crate::opaque::{PlainDate, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelativeTo {
    pub date: *const PlainDate,
    pub zoned: *const ZonedDateTime,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsRelativeTo {
    pub date: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate,
    pub zoned: *const crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime,
}

impl TemporalRsRelativeTo {
    #[inline]
    pub unsafe fn as_ffi(self) -> RelativeTo {
        // .date =
        // .zoned =
        RelativeTo {
            date: if !self.date.is_null() {
                crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::as_ffi(self.date)
            } else {
                std::ptr::null::<PlainDate>()
            },
            zoned: if !self.zoned.is_null() {
                crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::as_ffi(self.zoned)
            } else {
                std::ptr::null::<ZonedDateTime>()
            },
        }
    }
}
