// From third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.d.hpp, third_party/rust/chromium_crates_io/vendor/temporal_capi-v0_2/bindings/cpp/temporal_rs/Provider.hpp

use crate::imports::{temporal_rs_Provider_destroy, temporal_rs_Provider_empty, temporal_rs_Provider_new_zoneinfo64};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{DiplomatU32View,
Err__monostate, Ok__unique_ptr_Provider, result_unique_ptr_Provider_monostate};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Provider;
use crate::src::copies::lib::span::span_const_u32;

// *
// A time zone data provider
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
    #[inline]
    pub unsafe fn new_zoneinfo64(ret: *mut result_unique_ptr_Provider_monostate, data: span_const_u32) {
        let result = temporal_rs_Provider_new_zoneinfo64(DiplomatU32View { data: data.data(), len: data.size() });
        *ret = {
            if result.is_ok {
                result_unique_ptr_Provider_monostate::new_Ok__unique_ptr_Provider_ref(
                    &mut rt::scoped(Ok__unique_ptr_Provider::new(
                        &mut rt::scoped(unique_ptr_Provider::new_default_delete_Provider_0_Provider_ptr(
                            Self::FromFFI(result.ok),
                        ))
                        .0,
                    ))
                    .0,
                )
            } else {
                result_unique_ptr_Provider_monostate::new(rt::zeroed!(Err__monostate))
            }
        };
    }

    #[inline]
    pub unsafe fn empty() -> unique_ptr_Provider {
        let result = temporal_rs_Provider_empty();
        unique_ptr_Provider::new_default_delete_Provider_0_Provider_ptr(Self::FromFFI(result))
    }

    #[inline]
    pub unsafe fn AsFFI(this: *const Self) -> *const crate::opaque::Provider { this as *const crate::opaque::Provider }

    #[inline]
    pub unsafe fn FromFFI(ptr: *mut crate::opaque::Provider) -> *mut Self { ptr as *mut Self }

    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { temporal_rs_Provider_destroy(ptr as *mut crate::opaque::Provider); }
}
