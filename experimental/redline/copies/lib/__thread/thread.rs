// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__thread/thread.h

use crate::experimental::redline::commands::roundtrip_command::Harness_Run_Lambda;
use crate::experimental::redline::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_Lambda_ref_88_ab90d, __Cr___invoke_Lambda_Lambda_ref_88_cf019,
};
use crate::experimental::redline::engine::fuzzer::Worker_Launch_Lambda;
use crate::imports::{__Cr_ctor_93477, __thread_local_data, __throw_system_error};
use crate::lib::__memory::unique_ptr::{unique_ptr_1a9b, unique_ptr___thread_struct, unique_ptr_ebfa};
use crate::lib::__thread::support::pthread::__libcpp_thread_create;
use crate::lib::__thread::thread::{__thread_specific_ptr___thread_struct, __thread_struct, thread};
use crate::lib::__utility::integer_sequence::__integer_sequence_usize_0;
use crate::lib::tuple::{__Cr_get_T_1086_10293, __Cr_get_T_1086_98e19, tuple_96ed, tuple_b298};

#[inline]
pub unsafe fn __thread_execute_8e5e(__t: *mut tuple_b298, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_cf019(__Cr_get_T_1086_10293::<Harness_Run_Lambda>(__t));
}

#[inline]
pub unsafe fn __thread_execute_014a(__t: *mut tuple_96ed, p2: __integer_sequence_usize_0) {
    __Cr___invoke_Lambda_Lambda_ref_88_ab90d(__Cr_get_T_1086_10293::<Worker_Launch_Lambda>(__t));
}

pub unsafe fn __thread_proxy_183e(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_1a9b::new_165(__vp as *mut tuple_b298);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<Harness_Run_Lambda>(p.get())),
    );
    __thread_execute_8e5e(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_b5ac(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_ebfa::new_165(__vp as *mut tuple_96ed);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(__Cr_get_T_1086_98e19::<Worker_Launch_Lambda>(p.get())),
    );
    __thread_execute_014a(p.get(), rt::zeroed!(__integer_sequence_usize_0));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_cd37b(this: *mut Self, __f: *mut Harness_Run_Lambda) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_1a9b::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_b298>()) as *mut tuple_b298,
            tuple_b298::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_183e), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_1a9b::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_0_Lambda_ref_218_76c93(this: *mut Self, __f: *mut Worker_Launch_Lambda) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_165(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_ebfa::new_165(rt::new_at(
            rt::operator_new(size_of::<tuple_96ed>()) as *mut tuple_96ed,
            tuple_96ed::new_unique_ptr___thread_struct_ref(&raw mut tsp, __f),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_b5ac), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_ebfa::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
