// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/OwnedRelativeTo.hpp

use crate::imports::{
    temporal_rs_owned_relative_to_from_utf16_with_provider, temporal_rs_owned_relative_to_from_utf8_with_provider,
};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::{CapiTemporalError,
TemporalError};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatString16View,
DiplomatStringView, Err, Ok, result};
use crate::opaque::{PlainDate, ZonedDateTime};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CapiOwnedRelativeTo {
    pub date: Ptr<PlainDate>,
    pub zoned: Ptr<ZonedDateTime>,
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
    pub unsafe fn new() -> Self { Self { date: unique_ptr::new(), zoned: unique_ptr::new() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { date: unique_ptr::new_move(other.date.p()), zoned: unique_ptr::new_move(other.zoned.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.date.assign_move_unique_ptr_move_2(other.date.p());
        self.zoned.assign_move_unique_ptr_move_2(other.zoned.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.zoned.destroy_3();
        self.date.destroy_3();
    }
}

rt::forward!(OwnedRelativeTo as New: new() -> Self = Self::new);
rt::forward!(OwnedRelativeTo as NewWithZone<Ptr<OwnedRelativeTo>, false, (), (), (), false>: new(other: Ptr<OwnedRelativeTo>) -> Self = Self::new_move);

impl rt::Destroy for OwnedRelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut OwnedRelativeTo) { OwnedRelativeTo::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsOwnedRelativeToFromUtf8WithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsOwnedRelativeToFromUtf8WithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<CapiOwnedRelativeTo> { Ptr::new(&raw const self.bytes as *mut CapiOwnedRelativeTo) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsOwnedRelativeToFromUtf16WithProviderResult {
    pub bytes: [u64; 4],
    pub is_ok: bool,
}

impl TemporalRsOwnedRelativeToFromUtf16WithProviderResult {
    #[inline(always)]
    pub unsafe fn ok(&self) -> Ptr<CapiOwnedRelativeTo> { Ptr::new(&raw const self.bytes as *mut CapiOwnedRelativeTo) }

    #[inline(always)]
    pub unsafe fn err(&self) -> Ptr<CapiTemporalError> { Ptr::new(&raw const self.bytes as *mut CapiTemporalError) }
}

impl OwnedRelativeTo {
    #[inline]
    pub unsafe fn from_utf8_with_provider(ret: Ptr<result<Self, TemporalError>>, s: string_view, p: Ptr<Provider>) {
        let result: TemporalRsOwnedRelativeToFromUtf8WithProviderResult =
            rt::same_bytes(temporal_rs_owned_relative_to_from_utf8_with_provider(
                rt::same_bytes(DiplomatStringView { data: s.data(), len: s.size() }),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                <result<Self, TemporalError>>::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(Self::from_ffi(*result.ok())).0))).0,
                ))
            } else {
                <result<Self, TemporalError>>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_utf16_with_provider(ret: Ptr<result<Self, TemporalError>>, s: u16string_view, p: Ptr<Provider>) {
        let result: TemporalRsOwnedRelativeToFromUtf16WithProviderResult =
            rt::same_bytes(temporal_rs_owned_relative_to_from_utf16_with_provider(
                rt::same_bytes(DiplomatString16View { data: s.data(), len: s.size() }),
                p.as_ffi().raw(),
            ));
        *ret.m() = {
            if result.is_ok {
                <result<Self, TemporalError>>::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(&mut rt::scoped(Self::from_ffi(*result.ok())).0))).0,
                ))
            } else {
                <result<Self, TemporalError>>::from_err(Ptr::to(&mut Err::<TemporalError>::new(Ptr::to(
                    &mut TemporalError::from_ffi(*result.err()),
                ))))
            }
        };
    }

    #[inline]
    pub unsafe fn from_ffi(c_struct: CapiOwnedRelativeTo) -> Self {
        // .date =
        // .zoned =
        Self { date: unique_ptr::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate::from_ffi(c_struct.date)), zoned: unique_ptr::with_ptr(crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime::from_ffi(c_struct.zoned)) }
    }
}
