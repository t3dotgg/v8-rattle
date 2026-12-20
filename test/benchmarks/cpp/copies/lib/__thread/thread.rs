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
use crate::lib::__thread::support::pthread::__libcpp_thread_create;
use crate::lib::__thread::thread::{__thread_specific_ptr___thread_struct, __thread_struct, thread};
use crate::lib::__utility::integer_sequence::__integer_sequence_usize_0_1;
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr___thread_struct;
use crate::test_::benchmarks::cpp::copies::lib::__functional::function::__Cr_function_fn_25211;
use crate::test_::benchmarks::cpp::copies::lib::__memory::unique_ptr::unique_ptr_41ae;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke_function_fn_i32;
use crate::test_::benchmarks::cpp::copies::lib::tuple::{get_0_6cbe, get_1_54fc, get_2_329c, tuple_1a69};

#[inline]
pub unsafe fn __thread_execute_d29d(__t: *mut tuple_1a69, p2: __integer_sequence_usize_0_1) {
    __invoke_function_fn_i32(get_1_54fc(__t), *get_2_329c(__t));
}

pub unsafe fn __thread_proxy_3f59(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    let mut p = unique_ptr_41ae::new_6b05(__vp as *mut tuple_1a69);
    let ___p = rt::guard(&raw mut p);
    __thread_specific_ptr___thread_struct::set_pointer(
        __thread_local_data(),
        unique_ptr___thread_struct::release(get_0_6cbe(p.get())),
    );
    __thread_execute_d29d(p.get(), rt::zeroed!(__integer_sequence_usize_0_1));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn ctor_function_fn_ref_i32_0(this: *mut Self, __f: *const __Cr_function_fn_25211, __args: *mut i32) {
        let p_1 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        __Cr_ctor_93477(p_1);
        let mut tsp = unique_ptr___thread_struct::new_default_delete___thread_struct_0(p_1);
        let ___tsp = rt::guard(&raw mut tsp);
        let mut p = unique_ptr_41ae::new_6b05(rt::new_at(
            rt::operator_new(size_of::<tuple_1a69>()) as *mut tuple_1a69,
            tuple_1a69::new_70e8(&raw mut tsp, __f, __args),
        ));
        let ___p = rt::guard(&raw mut p);
        let ec = __libcpp_thread_create(&raw mut (*this).__t_, Some(__thread_proxy_3f59), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr_41ae::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
