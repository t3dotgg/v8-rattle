// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-zoneinfo64.cc, src/objects/js-temporal-zoneinfo64.h

use crate::imports::{udata_close_78, udata_getMemory_78, udata_getRawMemory_78, udata_open_78};
use crate::lib::__memory::unique_ptr::unique_ptr_Provider;
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_unique_ptr_Provider_0};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::third_party::icu::source::common::udatamem::UDataMemory;
use crate::lib::third_party::icu::source::common::unicode::utypes::{U_FAILURE, U_ZERO_ERROR};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::result_unique_ptr_Provider_monostate;

impl ZoneInfo64Provider {
    /// People should be using the singleton
    pub unsafe fn ctor(this: *mut Self) {
        (*this).provider = unique_ptr_Provider::new_157();
        let mut status = U_ZERO_ERROR;
        (*this).memory =
            udata_open_78(std::ptr::null::<i8>(), c"res".as_ptr(), c"zoneinfo64".as_ptr(), &raw mut status);
        if U_FAILURE(status) != 0 {
            unique_ptr_Provider::op_assign_unique_ptr_Provider_ref(
                &raw mut (*this).provider,
                &mut rt::scoped(Provider::empty()).0,
            );
            return;
        }
        // NOT udata_getLength: this ignores the header,
        // and we're parsing resb files with the header
        let mut length = (*(*this).memory).length;
        let data = udata_getRawMemory_78((*this).memory);
        if data.is_null() {
            unique_ptr_Provider::op_assign_unique_ptr_Provider_ref(
                &raw mut (*this).provider,
                &mut rt::scoped(Provider::empty()).0,
            );
            return;
        }
        // ICU4C sets length = -1 for the last entry in an offset TOC (.dat) archive
        // (e.g. when zoneinfo64.res is the final entry in a small-icu build) and for
        // all entries in a pointer TOC archive. Determine the exact byte length of
        // the ResB bundle from its self-describing index table (see res_init() in
        // ICU4C's uresdata.cpp).
        let mut resb_length: i32 = -1;
        let body = udata_getMemory_78((*this).memory);
        if !body.is_null() {
            let header_length: isize = rt::ptr_diff(body as *const u8, data as *const u8);
            let kUresIndexBundleTop: u32 = 3;
            let kMinResbBytes = ((1 + 1 + 3) * size_of::<u32>()) as isize;
            if header_length >= 0
                && header_length % 4 == 0
                && (length == -1 || length as isize >= header_length.wrapping_add(kMinResbBytes))
            {
                let body_32 = body as *const u32;
                // body_32[0] is the root resource word; body_32[1..] is indexes[].
                // indexes[URES_INDEX_LENGTH] & 0xff holds the length of indexes[].
                let index_length = *body_32.add(1) & 0xff;
                if index_length > kUresIndexBundleTop {
                    // indexes[URES_INDEX_BUNDLE_TOP] is the number of 32-bit words in the
                    // bundle body.
                    let bundle_top = *body_32.offset((1u32 + 3) as isize);
                    if bundle_top >= 1u32.wrapping_add(index_length) && bundle_top <= 0x1000000 {
                        resb_length = (header_length as i32)
                            .wrapping_add((bundle_top as usize).wrapping_mul(size_of::<u32>()) as i32);
                    }
                }
            }
        }
        if resb_length == -1 || (length != -1 && resb_length > length) {
            unique_ptr_Provider::op_assign_unique_ptr_Provider_ref(
                &raw mut (*this).provider,
                &mut rt::scoped(Provider::empty()).0,
            );
            return;
        }
        if length == -1 {
            length = resb_length;
        }
        // This really shouldn't happen: ICU4C pads these files
        // to 4 when baking them in
        // Length may not be known. If we're not OK with that, don't proceed.
        if length % 4 != 0 || length == -1 {
            unique_ptr_Provider::op_assign_unique_ptr_Provider_ref(
                &raw mut (*this).provider,
                &mut rt::scoped(Provider::empty()).0,
            );
            return;
        }
        let data_span =
            __Cr_span_af3c9::<u32, *const u32>::__Cr_new_T_usize_439_c8865(data as *const u32, (length / 4) as usize);
        let mut result = rt::room!(result_unique_ptr_Provider_monostate);
        Provider::new_zoneinfo64(&raw mut result, data_span);
        let _result = rt::guard(&raw mut result);
        if result_unique_ptr_Provider_monostate::diplomat_is_ok_const_a3803(&raw const result) {
            {
                rt::temp!(t_1, __Cr_optional_695cf<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>);
                result_unique_ptr_Provider_monostate::ok_unique_ptr_Provider(t_1.p(), &raw mut result);
                unique_ptr_Provider::op_assign_unique_ptr_Provider_ref(&raw mut (*this).provider, __Cr_optional_695cf::<unique_ptr_Provider, __optional_move_base_unique_ptr_Provider_0>::__Cr_value_afa9d(t_1.live()));
            }
        } else {
            unique_ptr_Provider::op_assign_unique_ptr_Provider_ref(
                &raw mut (*this).provider,
                &mut rt::scoped(Provider::empty()).0,
            );
        }
    }

    pub unsafe fn Singleton() -> *mut Self {
        // Allocate it so that it gets leaked (-Wno-exit-destructors)
        if ZoneInfo64Provider_Singleton_SINGLETON_guard.begin() {
            let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::ctor(p_1);
            *ZoneInfo64Provider_Singleton_SINGLETON.p() = p_1;
            ZoneInfo64Provider_Singleton_SINGLETON_guard.end();
        }
        *ZoneInfo64Provider_Singleton_SINGLETON.p()
    }
}

/// Allocate it so that it gets leaked (-Wno-exit-destructors)
pub static ZoneInfo64Provider_Singleton_SINGLETON: rt::Global<*mut ZoneInfo64Provider> = rt::Global::zeroed();

pub static ZoneInfo64Provider_Singleton_SINGLETON_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ZoneInfo64Provider {
    /// This destructor exists for completeness in case someone decides to use this
    /// as a stack value, though the default way of accessing this is via singleton.
    pub unsafe fn dtor(this: *mut Self) {
        // Release provider first since it
        // may reference memory
        unique_ptr_Provider::__Cr_op_assign_mutrtcvoid_bb5a8(
            &raw mut (*this).provider,
            std::ptr::null_mut::<rt::c_void>(),
        );
        // Then clean up memory
        // This ideally is a no-op when using static data

        if !(*this).memory.is_null() {
            udata_close_78((*this).memory);
        }
        unique_ptr_Provider::__Cr_dtor_48de0(&raw mut (*this).provider);
    }
}

/// This class wraps timezone data, either loaded from ICU4C or static data,
/// to be used with timezone-using temporal_rs APIs
///
/// Users should typically access this via
/// ZoneInfo64Provider::Singleton()
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneInfo64Provider {
    pub provider: unique_ptr_Provider,
    pub memory: *mut UDataMemory,
}

impl ZoneInfo64Provider {
    #[inline]
    pub unsafe fn Provider(this: *mut Self) -> *mut Provider { (*this).provider.op_deref() }
}
