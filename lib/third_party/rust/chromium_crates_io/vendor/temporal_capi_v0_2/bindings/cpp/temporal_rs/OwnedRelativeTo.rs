// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.hpp

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::fast::scope::New;
use crate::imports::{
    temporal_rs_owned_relative_to_from_utf16_with_provider, temporal_rs_owned_relative_to_from_utf8_with_provider,
};
use crate::lib::memory::{UniquePtrPlainDate, UniquePtrZonedDateTime};
use crate::lib::string::{CharTraitsI8, CharTraitsU16};
use crate::lib::string_view::basic_string_view;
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

/// *
/// GetTemporalRelativeToOption can create fresh PlainDate/ZonedDateTimes by parsing them,
/// we need a way to produce that result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OwnedRelativeTo {
    pub date: UniquePtrPlainDate,
    pub zoned: UniquePtrZonedDateTime,
}

impl OwnedRelativeTo {
    #[inline]
    pub unsafe fn new() -> Self { Self { date: UniquePtrPlainDate::new(), zoned: UniquePtrZonedDateTime::new() } }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            date: UniquePtrPlainDate::new_move(&raw mut (*p1).date),
            zoned: UniquePtrZonedDateTime::new_move(&raw mut (*p1).zoned),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        UniquePtrPlainDate::assign_move_unique_ptr_move_3(&raw mut (*this).date, &raw mut (*p1).date);
        UniquePtrZonedDateTime::assign_move_unique_ptr_move_3(&raw mut (*this).zoned, &raw mut (*p1).zoned);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrZonedDateTime::destroy_7(&raw mut (*this).zoned);
        UniquePtrPlainDate::destroy_7(&raw mut (*this).date);
    }
}

impl New for OwnedRelativeTo {
    #[inline(always)]
    unsafe fn new() -> Self { OwnedRelativeTo::new() }
}

impl modules_fuzztest::New<*mut OwnedRelativeTo, false, (), (), (), false> for OwnedRelativeTo {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { OwnedRelativeTo::new_move(p1) }
}

impl AssignMove<*mut OwnedRelativeTo, (), ()> for OwnedRelativeTo {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { OwnedRelativeTo::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for OwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OwnedRelativeTo::destroy(this) }
}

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
    pub unsafe fn from_utf8_with_provider(
        ret: *mut result<Self, TemporalError>,
        s: basic_string_view<i8, CharTraitsI8>,
        p: *const Provider,
    ) {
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
        s: basic_string_view<u16, CharTraitsU16>,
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
        Self { date: UniquePtrPlainDate::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::from_ffi(c_struct.date)), zoned: UniquePtrZonedDateTime::with_p(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(c_struct.zoned)) }
    }
}
