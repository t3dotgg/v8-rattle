// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Calendar.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Calendar.hpp

use crate::opaque;
use crate::imports::{temporal_rs_calendar_identifier, temporal_rs_calendar_kind};
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::DiplomatStringView;
use rt::{Place as _, Ptr, Text as _};

/// By and large one should not need to construct this type; it mostly exists
/// to represent calendar data found on other Temporal types, obtained via `.calendar()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Calendar {
    pub _empty: u8,
}

impl Calendar {
    #[inline]
    pub unsafe fn identifier(&self) -> string_view {
        let result: DiplomatStringView = rt::same_bytes(temporal_rs_calendar_identifier(self.as_ffi().raw()));
        string_view::with_value(result.data, result.len)
    }

    /// Returns the kind of this calendar
    #[inline]
    pub unsafe fn kind(&self) -> AnyCalendarKind {
        let result = temporal_rs_calendar_kind(self.as_ffi().raw());
        AnyCalendarKind::from_ffi(result)
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::Calendar> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::Calendar>) -> Ptr<Self> { ptr.cast() }
}
