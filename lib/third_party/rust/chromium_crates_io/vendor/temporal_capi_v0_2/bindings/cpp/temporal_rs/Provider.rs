// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.hpp

use crate::opaque;
use crate::imports::{temporal_rs_provider_destroy, temporal_rs_provider_empty, temporal_rs_provider_new_zoneinfo64};
use crate::lib::memory::UniquePtrProvider;
use crate::lib::span::span;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatU32View,
Err, Ok, ResultProvider};
use crate::lib::variant::monostate;
use crate::src::objects::string_forwarding_table::OperatorDelete;

/// *
/// A time zone data provider
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Provider {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemporalRsProviderNewZoneinfo64Result {
    pub ok: *mut opaque::Provider,
    pub is_ok: bool,
}

impl Provider {
    /// *
    /// Construct a provider backed by a zoneinfo64.res file
    ///
    /// This failing to construct is not a Temporal error, so it just returns ()
    #[inline]
    pub unsafe fn new_zoneinfo64(ret: *mut ResultProvider, data: span<u32, *const u32>) {
        let result = temporal_rs_provider_new_zoneinfo64(DiplomatU32View { data: data.data(), len: data.size() });
        *ret = {
            if result.is_ok {
                ResultProvider::new(
                    &mut rt::scoped(Ok::<UniquePtrProvider>::new(
                        &mut rt::scoped(UniquePtrProvider::with_p(Self::from_ffi(result.ok))).0,
                    ))
                    .0,
                )
            } else {
                ResultProvider::from_err_provider(rt::zeroed!(Err<monostate>))
            }
        };
    }

    /// *
    /// Fallback type in case construction does not work.
    #[inline]
    pub unsafe fn empty() -> UniquePtrProvider {
        let result = temporal_rs_provider_empty();
        UniquePtrProvider::with_p(Self::from_ffi(result))
    }

    #[inline]
    pub unsafe fn as_ffi(this: *const Self) -> *const opaque::Provider { this as *const opaque::Provider }

    #[inline]
    pub unsafe fn from_ffi(ptr: *mut opaque::Provider) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn operator_delete(ptr: *mut rt::c_void) { temporal_rs_provider_destroy(ptr as *mut opaque::Provider); }
}

impl OperatorDelete for Provider {
    #[inline(always)]
    unsafe fn operator_delete(ptr: *mut rt::c_void) { Provider::operator_delete(ptr) }
}
