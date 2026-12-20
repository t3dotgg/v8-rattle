// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Calendar.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Calendar.hpp

use crate::opaque;
use crate::imports::{temporal_rs_calendar_identifier, temporal_rs_calendar_kind};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;

/// *
/// By and large one should not need to construct this type; it mostly exists
/// to represent calendar data found on other Temporal types, obtained via `.calendar()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Calendar {
    pub _empty: u8,
}

impl Calendar {
    #[inline]
    pub unsafe fn identifier(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        let result = temporal_rs_calendar_identifier(Self::as_ffi(this));
        basic_string_view::with_s(result.data, result.len)
    }

    /// *
    /// Returns the kind of this calendar
    #[inline]
    pub unsafe fn kind(this: *const Self) -> AnyCalendarKind {
        let result = temporal_rs_calendar_kind(Self::as_ffi(this));
        AnyCalendarKind::from_ffi(result)
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::Calendar { this as *const opaque::Calendar }

    #[inline]
    pub unsafe fn from_ffi(ptr: *const opaque::Calendar) -> *const Self { ptr as *const Self }
}
