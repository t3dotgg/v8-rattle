// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Calendar.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Calendar.hpp

use crate::imports::{temporal_rs_Calendar_identifier, temporal_rs_Calendar_kind};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::temporal_rs_AnyCalendarKind;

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
    pub unsafe fn identifier(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        let result = temporal_rs_Calendar_identifier(Self::AsFFI(this));
        basic_string_view::<i8, char_traits_i8>::new_T(result.data, result.len)
    }

    /// *
    /// Returns the kind of this calendar
    #[inline]
    pub unsafe fn kind(this: *const Self) -> temporal_rs_AnyCalendarKind {
        let result = temporal_rs_Calendar_kind(Self::AsFFI(this));
        temporal_rs_AnyCalendarKind::FromFFI(result)
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::Calendar { this as *const crate::opaque::Calendar }

    #[inline]
    pub unsafe fn FromFFI(ptr: *const crate::opaque::Calendar) -> *const Self { ptr as *const Self }
}
