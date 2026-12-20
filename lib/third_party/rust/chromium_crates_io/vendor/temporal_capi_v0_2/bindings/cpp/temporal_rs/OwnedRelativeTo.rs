// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.hpp

use crate::imports::{
    temporal_rs_owned_relative_to_from_utf16_with_provider, temporal_rs_owned_relative_to_from_utf8_with_provider,
};
use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, result};
use crate::opaque::{PlainDate, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiOwnedRelativeTo {
    pub date: *mut PlainDate,
    pub zoned: *mut ZonedDateTime,
}

/// GetTemporalRelativeToOption can create fresh PlainDate/ZonedDateTimes by parsing them,
/// we need a way to produce that result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnedRelativeTo {
    pub date: unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>,
    pub zoned: unique_ptr<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>,
}

impl OwnedRelativeTo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { date: unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::new(), zoned: unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::new() }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { date: unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::new_move(&raw mut (*other).date), zoned: unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::new_move(&raw mut (*other).zoned) }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::assign_move_unique_ptr_3(&raw mut (*this).date, &raw mut (*other).date);
        unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::assign_move_unique_ptr_3(&raw mut (*this).zoned, &raw mut (*other).zoned);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::destroy_5(&raw mut (*this).zoned);
        unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::destroy_5(&raw mut (*this).date);
    }
}

rt::forward!(OwnedRelativeTo as New: new() -> Self = Self::new);
rt::forward!(OwnedRelativeTo as NewWithZone<*mut OwnedRelativeTo, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(OwnedRelativeTo as AssignMove<*mut OwnedRelativeTo, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(OwnedRelativeTo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for OwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwnedRelativeTo) { OwnedRelativeTo::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsOwnedRelativeToFromUtf8WithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsOwnedRelativeToFromUtf8WithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut CapiOwnedRelativeTo { &raw const self.bytes as *mut CapiOwnedRelativeTo }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsOwnedRelativeToFromUtf16WithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsOwnedRelativeToFromUtf16WithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut CapiOwnedRelativeTo { &raw const self.bytes as *mut CapiOwnedRelativeTo }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut CapiTemporalError { &raw const self.bytes as *mut CapiTemporalError }
}

impl OwnedRelativeTo {
    #[inline]
    pub unsafe fn from_utf8_with_provider(ret: *mut result<Self, TemporalError>, s: string_view, p: *const Provider) {
        let mut result = temporal_rs_owned_relative_to_from_utf8_with_provider(
            DiplomatStringView { data: s.data(), len: s.size() },
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<Self, TemporalError>>::new(
                    &mut rt::scoped(Ok::<Self>::new(&mut rt::scoped(Self::from_ffi(*result.ok())).0)).0,
                )
            } else {
                <result<Self, TemporalError>>::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16_with_provider(
        ret: *mut result<Self, TemporalError>,
        s: u16string_view,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_owned_relative_to_from_utf16_with_provider(
            DiplomatString16View { data: s.data(), len: s.size() },
            Provider::as_ffi(p),
        );
        *ret = {
            if result.is_ok {
                <result<Self, TemporalError>>::new(
                    &mut rt::scoped(Ok::<Self>::new(&mut rt::scoped(Self::from_ffi(*result.ok())).0)).0,
                )
            } else {
                <result<Self, TemporalError>>::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(
                    *result.err(),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn from_ffi(c_struct: CapiOwnedRelativeTo) -> Self {
        // .date =
        // .zoned =
        Self { date: unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::from_ffi(c_struct.date)), zoned: unique_ptr::<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime, default_delete<crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime>>::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(c_struct.zoned)) }
    }
}
