// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.hpp

use crate::imports::{temporal_rs_Provider_destroy, temporal_rs_Provider_empty, temporal_rs_Provider_new_zoneinfo64};
use crate::lib::__memory::unique_ptr::unique_ptr_Provider;
use crate::lib::__variant::monostate::monostate;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatU32View,
Err_, Ok_, result_unique_ptr_Provider_monostate};

/// *
/// A time zone data provider
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Provider {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct temporal_rs_Provider_new_zoneinfo64_result {
    pub ok: *mut crate::opaque::Provider,
    pub is_ok: bool,
}

impl Provider {
    /// *
    /// Construct a provider backed by a zoneinfo64.res file
    ///
    /// This failing to construct is not a Temporal error, so it just returns ()
    #[inline]
    pub unsafe fn new_zoneinfo64(
        ret: *mut result_unique_ptr_Provider_monostate,
        data: __Cr_span_af3c9<u32, *const u32>,
    ) {
        let result = temporal_rs_Provider_new_zoneinfo64(DiplomatU32View { data: data.data(), len: data.size() });
        *ret = {
            if result.is_ok {
                result_unique_ptr_Provider_monostate::new_Ok__unique_ptr_Provider_ref(
                    &mut rt::scoped(Ok_::<unique_ptr_Provider>::diplomat_new_T_45ef5(
                        &mut rt::scoped(unique_ptr_Provider::new_165(Self::FromFFI(result.ok))).0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Provider_monostate::new_Err__monostate_ref(rt::zeroed!(Err_<monostate>))
            }
        };
    }

    /// *
    /// Fallback type in case construction does not work.
    #[inline]
    pub unsafe fn empty() -> unique_ptr_Provider {
        let result = temporal_rs_Provider_empty();
        unique_ptr_Provider::new_165(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::Provider { this as *const crate::opaque::Provider }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::Provider) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { temporal_rs_Provider_destroy(ptr as *mut crate::opaque::Provider); }
}
