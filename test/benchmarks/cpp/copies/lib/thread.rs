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

use crate::imports::{__throw_system_error, construct_14};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::{__libcpp_thread_create, __thread_proxy_2, __thread_struct, thread};
use crate::lib::tuple::TupleThreadStructFnFunction;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __thread_proxy_plain(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy_2::<function<*const __policy_storage, i32>, _>(Ptr::new(p0)).raw()
}

impl thread {
    #[inline]
    pub unsafe fn construct_fn_function(&self, __f: Ptr<function<*const __policy_storage, i32>>, __args: Ptr<i32>) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>, p = unique_ptr::<TupleThreadStructFnFunction, default_delete<TupleThreadStructFnFunction>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructFnFunction>()).cast::<TupleThreadStructFnFunction>(), TupleThreadStructFnFunction::with_3_values_0_fn(tsp.p(), __f, __args))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
