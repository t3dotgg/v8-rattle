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

use crate::imports::{__Cr_ctor_93477, __thread_local_data, __throw_system_error};
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__thread::support::pthread::__libcpp_thread_create;
use crate::lib::__thread::thread::{__thread_specific_ptr___thread_struct, __thread_struct, thread};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2_3_4;
use crate::test_::common::copies::lib::__memory::unique_ptr::unique_ptr_884c;
use crate::test_::common::copies::lib::__type_traits::invoke::__invoke_fn_Engine_ptr_3983;
use crate::test_::common::copies::lib::tuple::{
    get_0_5477, get_1_92bd, get_2_fa24, get_3_f455, get_4_6b62, get_5_509e, tuple_b790,
};
use crate::third_party::wasm_api::wasm::{Engine, Shared_Module};

#[inline]
pub unsafe fn __thread_execute_5701(__t: *mut tuple_b790, p2: __integer_sequence_usize_0_1_2_3_4) {
    __invoke_fn_Engine_ptr_3983(
        *get_1_92bd(__t),
        *get_2_fa24(__t),
        *get_3_f455(__t),
        *get_4_6b62(__t),
        *get_5_509e(__t),
    );
}

pub unsafe fn __thread_proxy_838a(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_884c::new_9eef(__vp as *mut tuple_b790);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(get_0_5477(p.get())),
    );
    __thread_execute_5701(p.get(), rt::zeroed!(__integer_sequence_usize_0_1_2_3_4));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn ctor_fn_ref_f1b3(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
        __args: *mut *mut Engine,
        __args_3: *mut *mut Shared_Module,
        __args_4: *mut *mut mutex,
        __args_5: *mut i32,
    ) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_default_delete___thread_struct_0(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_884c::new_9eef(rt::new_at(
            rt::operator_new(size_of::<tuple_b790>()) as *mut tuple_b790,
            tuple_b790::new_1777(&raw mut tsp, __f, __args, __args_3, __args_4, __args_5),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_838a), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_884c::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
