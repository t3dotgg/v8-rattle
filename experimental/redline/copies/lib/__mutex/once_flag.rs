//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/once_flag.h

use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_Lambda_ref_88_85fa6, __Cr___invoke_Lambda_Lambda_ref_88_8773b,
};
use crate::experimental::redline::copies::lib::tuple::{
    __Cr_get_0_Lambda_ref_tuple_Lambda_ref_ref_1102_8fcf8, __Cr_get_0_Lambda_ref_tuple_Lambda_ref_ref_1102_dcaa3,
    __Cr_tuple_Lambda_ref_6da3b, __Cr_tuple_Lambda_ref_73d99,
};
use crate::experimental::redline::core_::program::Program_scopes_Lambda;
use crate::experimental::redline::exec::reprl::InitializeProcessOnce_Lambda;
use crate::imports::__call_once;
use crate::lib::__mutex::once_flag::once_flag;
use crate::lib::__utility::integer_sequence::__integer_sequence_usize_0;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___call_once_param_tuple_Lambda_ref_ce43a {
    pub __f_: *mut __Cr_tuple_Lambda_ref_6da3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___call_once_param_tuple_Lambda_ref_32d8b {
    pub __f_: *mut __Cr_tuple_Lambda_ref_73d99,
}

impl __Cr___call_once_param_tuple_Lambda_ref_ce43a {
    #[inline]
    pub unsafe fn new(__f: *mut __Cr_tuple_Lambda_ref_6da3b) -> Self { Self { __f_: __f } }
}

impl __Cr___call_once_param_tuple_Lambda_ref_32d8b {
    #[inline]
    pub unsafe fn new(__f: *mut __Cr_tuple_Lambda_ref_73d99) -> Self { Self { __f_: __f } }
}

impl __Cr___call_once_param_tuple_Lambda_ref_ce43a {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        __Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_742aa::call_0(
            &__Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_742aa { this_: this },
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }
}

impl __Cr___call_once_param_tuple_Lambda_ref_32d8b {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        __Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_5a187::call_0(
            &__Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_5a187 { this_: this },
            rt::zeroed!(__integer_sequence_usize_0),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_742aa {
    pub this_: *mut __Cr___call_once_param_tuple_Lambda_ref_ce43a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_5a187 {
    pub this_: *mut __Cr___call_once_param_tuple_Lambda_ref_32d8b,
}

impl __Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_742aa {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: __integer_sequence_usize_0) {
        __Cr___invoke_Lambda_Lambda_ref_88_85fa6(__Cr_get_0_Lambda_ref_tuple_Lambda_ref_ref_1102_dcaa3(
            (*(*this).this_).__f_,
        ));
    }
}

impl __Cr___call_once_param_tuple_Lambda_ref_call_Lambda_90_5a187 {
    #[inline]
    pub unsafe fn call_0(this: *const Self, p1: __integer_sequence_usize_0) {
        __Cr___invoke_Lambda_Lambda_ref_88_8773b(__Cr_get_0_Lambda_ref_tuple_Lambda_ref_ref_1102_8fcf8(
            (*(*this).this_).__f_,
        ));
    }
}

pub unsafe fn __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_fd242(__vp: *mut rt::c_void) {
    let p = __vp as *mut __Cr___call_once_param_tuple_Lambda_ref_ce43a;
    __Cr___call_once_param_tuple_Lambda_ref_ce43a::call(p);
}

pub unsafe fn __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_a4d40(__vp: *mut rt::c_void) {
    let p = __vp as *mut __Cr___call_once_param_tuple_Lambda_ref_32d8b;
    __Cr___call_once_param_tuple_Lambda_ref_32d8b::call(p);
}

#[inline]
pub unsafe fn __libcpp_acquire_load_usize(__value: *const usize) -> usize { rt::atomic_load(__value, 2i32) }

#[inline]
pub unsafe fn __Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_8709e(
    __flag: *mut once_flag,
    __func: *mut Program_scopes_Lambda,
) {
    if __libcpp_acquire_load_usize(&raw const (*__flag).__state_) != once_flag::_Complete {
        let mut f = __Cr_tuple_Lambda_ref_6da3b::new_Lambda_0(__func);
        let mut p = __Cr___call_once_param_tuple_Lambda_ref_ce43a::new(&raw mut f);
        __call_once(
            &raw mut (*__flag).__state_,
            &raw mut p as *mut rt::c_void,
            rt::c_callback(Some(
                __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_fd242 as unsafe fn(*mut rt::c_void),
            )),
        );
    }
}

#[inline]
pub unsafe fn __Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_98632(
    __flag: *mut once_flag,
    __func: *mut InitializeProcessOnce_Lambda,
) {
    if __libcpp_acquire_load_usize(&raw const (*__flag).__state_) != once_flag::_Complete {
        let mut f = __Cr_tuple_Lambda_ref_73d99::new_Lambda_0(__func);
        let mut p = __Cr___call_once_param_tuple_Lambda_ref_32d8b::new(&raw mut f);
        __call_once(
            &raw mut (*__flag).__state_,
            &raw mut p as *mut rt::c_void,
            rt::c_callback(Some(
                __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_a4d40 as unsafe fn(*mut rt::c_void),
            )),
        );
    }
}
