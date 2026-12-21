// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.hpp

use crate::opaque;
use crate::imports::{temporal_rs_provider_destroy, temporal_rs_provider_empty, temporal_rs_provider_new_zoneinfo64};
use crate::lib::memory::{OperatorDelete, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatU32View,
Err, Ok, ResultProvider};
use crate::lib::variant::monostate;
use rt::{Place as _, Ptr, Text as _};

/// A time zone data provider
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Provider {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsProviderNewZoneinfo64Result {
    pub ok: Ptr<opaque::Provider>,
    pub is_ok: bool,
}

impl Provider {
    /// Construct a provider backed by a zoneinfo64.res file
    ///
    /// This failing to construct is not a Temporal error, so it just returns ()
    #[inline]
    pub unsafe fn new_zoneinfo64(ret: Ptr<ResultProvider>, data: span<u32>) {
        let result: TemporalRsProviderNewZoneinfo64Result =
            rt::same_bytes(temporal_rs_provider_new_zoneinfo64(rt::same_bytes(DiplomatU32View {
                data: data.data(),
                len: data.size(),
            })));
        *ret.m() = {
            if result.is_ok {
                ResultProvider::new(Ptr::to(
                    &mut rt::scoped(Ok::new(Ptr::to(
                        &mut rt::scoped(unique_ptr::<Self, default_delete<Self>>::with_ptr(Self::from_ffi(result.ok)))
                            .0,
                    )))
                    .0,
                ))
            } else {
                ResultProvider::from_err(rt::zeroed!(Err<monostate>))
            }
        };
    }

    /// Fallback type in case construction does not work.
    #[inline]
    pub unsafe fn empty() -> unique_ptr<Self, default_delete<Self>> {
        let result = Ptr::new(temporal_rs_provider_empty());
        unique_ptr::with_ptr(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(&self) -> Ptr<opaque::Provider> { self.p().cast() }

    #[inline]
    pub unsafe fn from_ffi(ptr: Ptr<opaque::Provider>) -> Ptr<Self> { ptr.cast() }

    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) {
        temporal_rs_provider_destroy(ptr.raw() as *mut opaque::Provider);
    }
}

rt::forward!(Provider as OperatorDelete: operator_delete(ptr: Ptr<rt::c_void>) = Self::operator_delete);
