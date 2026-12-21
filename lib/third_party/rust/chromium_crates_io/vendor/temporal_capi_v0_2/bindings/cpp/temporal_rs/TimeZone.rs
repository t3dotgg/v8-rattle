// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/TimeZone.hpp

use crate::imports::{
    temporal_rs_time_zone_identifier_with_provider, temporal_rs_time_zone_try_from_identifier_str_with_provider,
    temporal_rs_time_zone_try_from_offset_str, temporal_rs_time_zone_try_from_str_with_provider,
    temporal_rs_time_zone_utc_with_provider, temporal_rs_time_zone_zero,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatStringView,
Err, Ok, result, write_from_string};
use crate::lib::variant::{VariantString, VariantTimeZone};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn ok(&self) -> Ptr<CapiTimeZone> { Ptr::new(&raw const self.err as *mut CapiTimeZone) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneTryFromOffsetStrResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsTimeZoneTryFromOffsetStrResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<CapiTimeZone> { Ptr::new(&raw const self.err as *mut CapiTimeZone) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsTimeZoneTryFromStrWithProviderResult {
    pub err: CapiTemporalError,
    pub is_ok: bool,
}

impl TemporalRsTimeZoneTryFromStrWithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<CapiTimeZone> { Ptr::new(&raw const self.err as *mut CapiTimeZone) }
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
    pub unsafe fn ok(&self) -> Ptr<CapiTimeZone> { Ptr::new(&raw const self.err as *mut CapiTimeZone) }
}

impl TimeZone {
    #[inline]
    pub unsafe fn try_from_identifier_str_with_provider(
        ident: string_view,
        p: Ptr<Provider>,
    ) -> result<Self, TemporalError, VariantTimeZone> {
        let result: TemporalRsTimeZoneTryFromIdentifierStrWithProviderResult =
            rt::same_bytes(temporal_rs_time_zone_try_from_identifier_str_with_provider(
                rt::same_bytes(DiplomatStringView { data: ident.data(), len: ident.size() }),
                p.as_ffi().raw(),
            ));
        if result.is_ok {
            result::<Self, TemporalError, VariantTimeZone>::from_time_zone(Ptr::to(&mut Ok::<Self>::from_time_zone(
                Ptr::to(&mut Self::from_ffi(*result.ok())),
            )))
        } else {
            result::<Self, TemporalError, VariantTimeZone>::from_err_2(Ptr::to(&mut Err::<TemporalError>::new(
                Ptr::to(&mut TemporalError::from_ffi(result.err)),
            )))
        }
    }

    #[inline]
    pub unsafe fn try_from_offset_str(ident: string_view) -> result<Self, TemporalError, VariantTimeZone> {
        let result: TemporalRsTimeZoneTryFromOffsetStrResult =
            rt::same_bytes(temporal_rs_time_zone_try_from_offset_str(rt::same_bytes(DiplomatStringView {
                data: ident.data(),
                len: ident.size(),
            })));
        if result.is_ok {
            result::<Self, TemporalError, VariantTimeZone>::from_time_zone(Ptr::to(&mut Ok::<Self>::from_time_zone(
                Ptr::to(&mut Self::from_ffi(*result.ok())),
            )))
        } else {
            result::<Self, TemporalError, VariantTimeZone>::from_err_2(Ptr::to(&mut Err::<TemporalError>::new(
                Ptr::to(&mut TemporalError::from_ffi(result.err)),
            )))
        }
    }

    #[inline]
    pub unsafe fn try_from_str_with_provider(
        ident: string_view,
        p: Ptr<Provider>,
    ) -> result<Self, TemporalError, VariantTimeZone> {
        let result: TemporalRsTimeZoneTryFromStrWithProviderResult =
            rt::same_bytes(temporal_rs_time_zone_try_from_str_with_provider(
                rt::same_bytes(DiplomatStringView { data: ident.data(), len: ident.size() }),
                p.as_ffi().raw(),
            ));
        if result.is_ok {
            result::<Self, TemporalError, VariantTimeZone>::from_time_zone(Ptr::to(&mut Ok::<Self>::from_time_zone(
                Ptr::to(&mut Self::from_ffi(*result.ok())),
            )))
        } else {
            result::<Self, TemporalError, VariantTimeZone>::from_err_2(Ptr::to(&mut Err::<TemporalError>::new(
                Ptr::to(&mut TemporalError::from_ffi(result.err)),
            )))
        }
    }

    #[inline]
    pub unsafe fn identifier_with_provider(
        &self,
        ret: Ptr<result<string, TemporalError, VariantString>>,
        p: Ptr<Provider>,
    ) {
        rt::scoped!(string, output = string::new());
        let mut write = write_from_string(output.p());
        let result: TemporalRsTimeZoneIdentifierWithProviderResult = rt::same_bytes(
            temporal_rs_time_zone_identifier_with_provider(self.as_ffi(), p.as_ffi().raw(), write.p().raw()),
        );
        *ret.m() = {
            if result.is_ok {
                result::<string, TemporalError, VariantString>::new(Ptr::to(&mut rt::scoped(Ok::new(output.p())).0))
            } else {
                result::<string, TemporalError, VariantString>::from_err(Ptr::to(&mut Err::<TemporalError>::new(
                    Ptr::to(&mut TemporalError::from_ffi(result.err)),
                )))
            }
        };
    }

    #[inline]
    pub unsafe fn utc_with_provider(p: Ptr<Provider>) -> result<Self, TemporalError, VariantTimeZone> {
        let result: TemporalRsTimeZoneUtcWithProviderResult =
            rt::same_bytes(temporal_rs_time_zone_utc_with_provider(p.as_ffi().raw()));
        if result.is_ok {
            result::<Self, TemporalError, VariantTimeZone>::from_time_zone(Ptr::to(&mut Ok::<Self>::from_time_zone(
                Ptr::to(&mut Self::from_ffi(*result.ok())),
            )))
        } else {
            result::<Self, TemporalError, VariantTimeZone>::from_err_2(Ptr::to(&mut Err::<TemporalError>::new(
                Ptr::to(&mut TemporalError::from_ffi(result.err)),
            )))
        }
    }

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
    pub unsafe fn as_ffi(&self) -> CapiTimeZone {
        // .offset_minutes =
        // .resolved_id =
        // .normalized_id =
        // .is_iana_id =
        CapiTimeZone {
            offset_minutes: self.offset_minutes,
            resolved_id: self.resolved_id,
            normalized_id: self.normalized_id,
            is_iana_id: self.is_iana_id,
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
