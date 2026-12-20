// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.hpp

use crate::imports::{
    temporal_rs_time_zone_identifier_with_provider, temporal_rs_time_zone_try_from_identifier_str_with_provider,
    temporal_rs_time_zone_try_from_offset_str, temporal_rs_time_zone_try_from_str_with_provider,
    temporal_rs_time_zone_utc_with_provider, temporal_rs_time_zone_zero,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err, Ok, ResultString, ResultTimeZone, write_from_string};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiTimeZone {
    pub offset_minutes: i16,
    pub resolved_id: usize,
    pub normalized_id: usize,
    pub is_iana_id: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZoneOption {
    pub ok: CapiTimeZone,
    pub is_ok: bool,
}

/// *
/// A type representing a time zone over FFI.
///
/// It is not recommended to directly manipulate the fields of this type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeZone {
    pub offset_minutes: i16,
    pub resolved_id: usize,
    pub normalized_id: usize,
    pub is_iana_id: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneTryFromIdentifierStrWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsTimeZoneTryFromIdentifierStrWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut CapiTimeZone { &raw const self.err as *mut CapiTimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneTryFromOffsetStrResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsTimeZoneTryFromOffsetStrResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut CapiTimeZone { &raw const self.err as *mut CapiTimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneTryFromStrWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsTimeZoneTryFromStrWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut CapiTimeZone { &raw const self.err as *mut CapiTimeZone }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneIdentifierWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneUtcWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsTimeZoneUtcWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> *mut CapiTimeZone { &raw const self.err as *mut CapiTimeZone }
}

impl TimeZone {
    #[inline]
    pub unsafe fn try_from_identifier_str_with_provider(
        ident: basic_string_view<i8, CharTraitsI8>,
        p: *const Provider,
    ) -> ResultTimeZone {
        let mut result = temporal_rs_time_zone_try_from_identifier_str_with_provider(
            DiplomatStringView { data: ident.data(), len: ident.size() },
            Provider::as_ffi(p),
        );
        if result.is_ok {
            ResultTimeZone::from_time_zone(&mut Ok::<Self>::from_time_zone(&mut Self::from_ffi(*result.ok())))
        } else {
            ResultTimeZone::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)))
        }
    }

    #[inline]
    pub unsafe fn try_from_offset_str(ident: basic_string_view<i8, CharTraitsI8>) -> ResultTimeZone {
        let mut result =
            temporal_rs_time_zone_try_from_offset_str(DiplomatStringView { data: ident.data(), len: ident.size() });
        if result.is_ok {
            ResultTimeZone::from_time_zone(&mut Ok::<Self>::from_time_zone(&mut Self::from_ffi(*result.ok())))
        } else {
            ResultTimeZone::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)))
        }
    }

    #[inline]
    pub unsafe fn try_from_str_with_provider(
        ident: basic_string_view<i8, CharTraitsI8>,
        p: *const Provider,
    ) -> ResultTimeZone {
        let mut result = temporal_rs_time_zone_try_from_str_with_provider(
            DiplomatStringView { data: ident.data(), len: ident.size() },
            Provider::as_ffi(p),
        );
        if result.is_ok {
            ResultTimeZone::from_time_zone(&mut Ok::<Self>::from_time_zone(&mut Self::from_ffi(*result.ok())))
        } else {
            ResultTimeZone::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)))
        }
    }

    #[inline]
    pub unsafe fn identifier_with_provider(ret: *mut ResultString, this: *const Self, p: *const Provider) {
        rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
        let mut write = write_from_string(output);
        let result =
            temporal_rs_time_zone_identifier_with_provider(Self::as_ffi(this), Provider::as_ffi(p), &raw mut write);
        {
            rt::temp!(t, Ok<basic_string<i8>>);
            if result.is_ok {
                Ok::<basic_string<i8>>::construct(t.p(), output);
                ResultString::construct(ret, t.live());
            } else {
                *ret = ResultString::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)));
            }
        }
    }

    #[inline]
    pub unsafe fn utc_with_provider(p: *const Provider) -> ResultTimeZone {
        let mut result = temporal_rs_time_zone_utc_with_provider(Provider::as_ffi(p));
        if result.is_ok {
            ResultTimeZone::from_time_zone(&mut Ok::<Self>::from_time_zone(&mut Self::from_ffi(*result.ok())))
        } else {
            ResultTimeZone::from_err(&mut Err::<TemporalError>::new(&mut TemporalError::from_ffi(result.err)))
        }
    }

    /// *
    /// Create a TimeZone that represents +00:00
    ///
    /// This is the only way to infallibly make a TimeZone without compiled_data,
    /// and can be used as a fallback.
    #[inline]
    pub unsafe fn zero() -> Self {
        let result = temporal_rs_time_zone_zero();
        Self::from_ffi(result)
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> CapiTimeZone {
        // .offset_minutes =
        // .resolved_id =
        // .normalized_id =
        // .is_iana_id =
        CapiTimeZone {
            offset_minutes: (*this).offset_minutes,
            resolved_id: (*this).resolved_id,
            normalized_id: (*this).normalized_id,
            is_iana_id: (*this).is_iana_id,
        }
    }

    #[inline]
    pub unsafe fn from_ffi(c_struct: CapiTimeZone) -> Self {
        // .offset_minutes =
        // .resolved_id =
        // .normalized_id =
        // .is_iana_id =
        Self {
            offset_minutes: c_struct.offset_minutes,
            resolved_id: c_struct.resolved_id,
            normalized_id: c_struct.normalized_id,
            is_iana_id: c_struct.is_iana_id,
        }
    }
}
