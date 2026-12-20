// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.hpp

use crate::imports::{
    temporal_rs_OwnedRelativeTo_from_utf16_with_provider, temporal_rs_OwnedRelativeTo_from_utf8_with_provider,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_PlainDate, unique_ptr_ZonedDateTime};
use crate::lib::__string::char_traits::{char_traits_i8, char_traits_u16};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{capi_TemporalError,
temporal_rs_TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err_, Ok_, result};
use crate::opaque::{PlainDate, ZonedDateTime};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct capi_OwnedRelativeTo {
    pub date: *mut PlainDate,
    pub zoned: *mut ZonedDateTime,
}

/// *
/// GetTemporalRelativeToOption can create fresh PlainDate/ZonedDateTimes by parsing them,
/// we need a way to produce that result.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_OwnedRelativeTo {
    pub date: unique_ptr_PlainDate,
    pub zoned: unique_ptr_ZonedDateTime,
}

impl rt::Destroy for temporal_rs_OwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut temporal_rs_OwnedRelativeTo) { temporal_rs_OwnedRelativeTo::dtor(this) }
}

impl temporal_rs_OwnedRelativeTo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { date: unique_ptr_PlainDate::new_157(), zoned: unique_ptr_ZonedDateTime::new_157() }
    }

    #[inline]
    pub unsafe fn new_OwnedRelativeTo_ref(p1: *mut Self) -> Self {
        Self {
            date: unique_ptr_PlainDate::new(&raw mut (*p1).date),
            zoned: unique_ptr_ZonedDateTime::new(&raw mut (*p1).zoned),
        }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        unique_ptr_PlainDate::op_assign_unique_ptr_PlainDate_ref(&raw mut (*this).date, &raw mut (*p1).date);
        unique_ptr_ZonedDateTime::op_assign_unique_ptr_ZonedDateTime_ref(&raw mut (*this).zoned, &raw mut (*p1).zoned);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_ZonedDateTime::__Cr_dtor_b449e(&raw mut (*this).zoned);
        unique_ptr_PlainDate::__Cr_dtor_ce774(&raw mut (*this).date);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_OwnedRelativeTo_from_utf8_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_OwnedRelativeTo_from_utf8_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_OwnedRelativeTo { &raw const self.bytes as *mut capi_OwnedRelativeTo }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_OwnedRelativeTo_from_utf16_with_provider_result {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl temporal_rs_OwnedRelativeTo_from_utf16_with_provider_result {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut capi_OwnedRelativeTo { &raw const self.bytes as *mut capi_OwnedRelativeTo }

    #[inline(always)]
    pub unsafe fn err(&self) -> *mut capi_TemporalError { &raw const self.bytes as *mut capi_TemporalError }
}

impl temporal_rs_OwnedRelativeTo {
    #[inline]
    pub unsafe fn from_utf8_with_provider(
        ret: *mut result<Self, temporal_rs_TemporalError>,
        s: basic_string_view<i8, char_traits_i8>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_OwnedRelativeTo_from_utf8_with_provider(
            DiplomatStringView { data: s.data(), len: s.size() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<Self, temporal_rs_TemporalError>>::new_Ok__OwnedRelativeTo_ref(
                    &mut rt::scoped(Ok_::<Self>::new_OwnedRelativeTo_ref(
                        &mut rt::scoped(Self::FromFFI(*result.ok())).0,
                    ))
                    .0,
                )
            } else {
                <result<Self, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<
                    temporal_rs_TemporalError,
                >::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16_with_provider(
        ret: *mut result<Self, temporal_rs_TemporalError>,
        s: basic_string_view<u16, char_traits_u16>,
        p: *const Provider,
    ) {
        let mut result = temporal_rs_OwnedRelativeTo_from_utf16_with_provider(
            DiplomatString16View { data: s.data(), len: s.size() },
            Provider::AsFFI(p),
        );
        *ret = {
            if result.is_ok {
                <result<Self, temporal_rs_TemporalError>>::new_Ok__OwnedRelativeTo_ref(
                    &mut rt::scoped(Ok_::<Self>::new_OwnedRelativeTo_ref(
                        &mut rt::scoped(Self::FromFFI(*result.ok())).0,
                    ))
                    .0,
                )
            } else {
                <result<Self, temporal_rs_TemporalError>>::diplomat_new_Err__TemporalError_ref_3c7b1(&mut Err_::<
                    temporal_rs_TemporalError,
                >::new(
                    &mut temporal_rs_TemporalError::FromFFI(*result.err()),
                ))
            }
        };
    }

    #[inline]
    pub unsafe fn FromFFI(c_struct: capi_OwnedRelativeTo) -> Self {
        // .date =
        // .zoned =
        Self { date: unique_ptr_PlainDate::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::FromFFI(c_struct.date)), zoned: unique_ptr_ZonedDateTime::new_165(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::FromFFI(c_struct.zoned)) }
    }
}
