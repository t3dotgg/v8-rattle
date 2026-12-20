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
use crate::experimental::redline::copies::lib::tuple::{
    TupleThreadStructLaunchClosure, TupleThreadStructRunClosure, get_0_launch_closure, get_0_run_closure,
};
use crate::experimental::redline::engine::fuzzer::LaunchClosure;
use crate::imports::{__thread_local_data, __throw_system_error, construct_14};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::{__libcpp_thread_create, __thread_execute, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::utility::__integer_sequence_0;

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>, p = unique_ptr::<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>::with_p(__vp as *mut TupleThreadStructRunClosure));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_0_run_closure(p.get())),
    );
    __thread_execute::<TupleThreadStructRunClosure, HarnessRunClosure>(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_2(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>, p = unique_ptr::<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>::with_p(__vp as *mut TupleThreadStructLaunchClosure));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_0_launch_closure(p.get())),
    );
    __thread_execute::<TupleThreadStructLaunchClosure, LaunchClosure>(p.get(), rt::zeroed!(__integer_sequence_0));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn construct_from_run_closure(this: *mut Self, __f: *mut HarnessRunClosure) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>, p = unique_ptr::<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructRunClosure>()) as *mut TupleThreadStructRunClosure, TupleThreadStructRunClosure::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructRunClosure, default_delete<TupleThreadStructRunClosure>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_launch_closure(this: *mut Self, __f: *mut LaunchClosure) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>, p = unique_ptr::<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructLaunchClosure>()) as *mut TupleThreadStructLaunchClosure, TupleThreadStructLaunchClosure::new(&raw mut tsp, __f))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_2), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructLaunchClosure, default_delete<TupleThreadStructLaunchClosure>>::release(
                &raw mut p,
            );
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
