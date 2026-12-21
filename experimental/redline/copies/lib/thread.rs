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

use crate::experimental::redline::commands::roundtrip_command::HarnessRunClosure;
use crate::experimental::redline::copies::lib::tuple::{TupleThreadStructLaunchClosure, TupleThreadStructRunClosure};
use crate::experimental::redline::engine::fuzzer::LaunchClosure;
use crate::imports::{__throw_system_error, construct_14};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::{__libcpp_thread_create, __thread_proxy, __thread_struct, thread};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __thread_proxy_plain(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructRunClosure, _>(Ptr::new(p0)).raw()
}

pub unsafe fn __thread_proxy_plain_2(p0: *mut rt::c_void) -> *mut rt::c_void {
    __thread_proxy::<TupleThreadStructLaunchClosure, _>(Ptr::new(p0)).raw()
}

impl thread {
    #[inline]
    pub unsafe fn construct_from_run_closure(&self, __f: Ptr<HarnessRunClosure>) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>, p = unique_ptr::<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructRunClosure>()).cast::<TupleThreadStructRunClosure>(), TupleThreadStructRunClosure::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_launch_closure(&self, __f: Ptr<LaunchClosure>) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>, p = unique_ptr::<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructLaunchClosure>()).cast::<TupleThreadStructLaunchClosure>(), TupleThreadStructLaunchClosure::new(tsp.p(), __f))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain_2), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
