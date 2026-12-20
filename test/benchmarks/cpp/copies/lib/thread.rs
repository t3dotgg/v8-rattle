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

use std::ptr;
use crate::imports::{__thread_local_data, __throw_system_error, construct_14};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::{__libcpp_thread_create, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::tuple::{TupleThreadStructFnFunction, get_mut_0, get_mut_1, get_mut_2_2};
use crate::lib::type_traits::__invoke_with_2_args_3;
use crate::lib::utility::__integer_sequence_2;

#[inline]
pub unsafe fn __thread_execute(__t: *mut TupleThreadStructFnFunction, p2: __integer_sequence_2) {
    __invoke_with_2_args_3(get_mut_1(__t), *get_mut_2_2(__t));
}

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>, p = unique_ptr::<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>::with_ptr(__vp as *mut TupleThreadStructFnFunction));
    __thread_specific_ptr::set_pointer(__thread_local_data(), unique_ptr::release(get_mut_0(p.get())));
    __thread_execute(p.get(), rt::zeroed!(__integer_sequence_2));
    ptr::null_mut()
}

impl thread {
    #[inline]
    pub unsafe fn construct_fn_function(
        this: *mut Self,
        __f: *const function<*const __policy_storage, i32>,
        __args: *mut i32,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>, p = unique_ptr::<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructFnFunction>()) as *mut TupleThreadStructFnFunction, TupleThreadStructFnFunction::with_3_values_0_fn(&raw mut tsp, __f, __args))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
