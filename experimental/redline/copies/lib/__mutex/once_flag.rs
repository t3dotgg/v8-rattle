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
use crate::experimental::redline::core_::program::Program_scopes_Lambda;
use crate::experimental::redline::exec::reprl::InitializeProcessOnce_Lambda;
use crate::imports::__call_once;
use crate::lib::__mutex::once_flag::{__call_once_param, __call_once_param_call_Lambda, once_flag};
use crate::lib::__utility::integer_sequence::__integer_sequence_usize_0;
use crate::lib::tuple::{__Cr_get_T_1102_8b057, __Cr_tuple_39ed7};

impl __call_once_param<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_call_edab7(this: *mut Self) {
        __call_once_param_call_Lambda::<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>>::__Cr_call_0___integer_sequence_usize_0_const_90_327c3(&__call_once_param_call_Lambda::<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>> { this_: this }, rt::zeroed!(__integer_sequence_usize_0));
    }
}

impl __call_once_param<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_call_65f29(this: *mut Self) {
        __call_once_param_call_Lambda::<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>>::__Cr_call_0___integer_sequence_usize_0_const_90_827f5(&__call_once_param_call_Lambda::<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>> { this_: this }, rt::zeroed!(__integer_sequence_usize_0));
    }
}

impl __call_once_param_call_Lambda<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_call_0___integer_sequence_usize_0_const_90_327c3(
        this: *const Self,
        p1: __integer_sequence_usize_0,
    ) {
        __Cr___invoke_Lambda_Lambda_ref_88_85fa6(__Cr_get_T_1102_8b057::<Program_scopes_Lambda>((*(*this).this_).__f_));
    }
}

impl __call_once_param_call_Lambda<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_call_0___integer_sequence_usize_0_const_90_827f5(
        this: *const Self,
        p1: __integer_sequence_usize_0,
    ) {
        __Cr___invoke_Lambda_Lambda_ref_88_8773b(__Cr_get_T_1102_8b057::<InitializeProcessOnce_Lambda>(
            (*(*this).this_).__f_,
        ));
    }
}

pub unsafe fn __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_fd242(__vp: *mut rt::c_void) {
    let p = __vp as *mut __call_once_param<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>>;
    __call_once_param::<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>>::__Cr_call_edab7(p);
}

pub unsafe fn __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_a4d40(__vp: *mut rt::c_void) {
    let p = __vp as *mut __call_once_param<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>>;
    __call_once_param::<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>>::__Cr_call_65f29(p);
}

#[inline]
pub unsafe fn __libcpp_acquire_load_usize(__value: *const usize) -> usize { rt::atomic_load(__value, 2i32) }

#[inline]
pub unsafe fn __Cr_call_once_Lambda_once_flag_ref_Lambda_ref_132_8709e(
    __flag: *mut once_flag,
    __func: *mut Program_scopes_Lambda,
) {
    if __libcpp_acquire_load_usize(&raw const (*__flag).__state_) != once_flag::_Complete {
        let mut f = __Cr_tuple_39ed7::<*mut Program_scopes_Lambda>::__Cr_new_T_617_7c417(__func);
        let mut p = __call_once_param::<__Cr_tuple_39ed7<*mut Program_scopes_Lambda>>::new(&raw mut f);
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
        let mut f = __Cr_tuple_39ed7::<*mut InitializeProcessOnce_Lambda>::__Cr_new_T_617_7c417(__func);
        let mut p = __call_once_param::<__Cr_tuple_39ed7<*mut InitializeProcessOnce_Lambda>>::new(&raw mut f);
        __call_once(
            &raw mut (*__flag).__state_,
            &raw mut p as *mut rt::c_void,
            rt::c_callback(Some(
                __Cr___call_once_proxy_tuple_Lambda_ref_void_ptr_111_a4d40 as unsafe fn(*mut rt::c_void),
            )),
        );
    }
}
