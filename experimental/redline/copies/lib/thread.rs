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
use crate::experimental::redline::engine::fuzzer::LaunchClosure;
use crate::imports::{__thread_local_data, __throw_system_error, construct_14};
use crate::lib::memory::{
    UniquePtrThreadStruct, UniquePtrThreadStructUniquePtrTupleLaunchClosure,
    UniquePtrThreadStructUniquePtrTupleRunClosure,
};
use crate::lib::thread::{__libcpp_thread_create, __thread_execute, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::tuple::{get_0_tuple_ref, tuple_2};
use crate::lib::utility::IntegerSequence0_3;

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleRunClosure,
        p = UniquePtrThreadStructUniquePtrTupleRunClosure::with_p(
            __vp as *mut tuple_2<UniquePtrThreadStruct, HarnessRunClosure>
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<UniquePtrThreadStruct, HarnessRunClosure>(p.get())),
    );
    __thread_execute::<HarnessRunClosure>(p.get(), rt::zeroed!(IntegerSequence0_3));
    std::ptr::null_mut::<rt::c_void>()
}

pub unsafe fn __thread_proxy_2(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleLaunchClosure,
        p = UniquePtrThreadStructUniquePtrTupleLaunchClosure::with_p(
            __vp as *mut tuple_2<UniquePtrThreadStruct, LaunchClosure>
        )
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_tuple_ref::<UniquePtrThreadStruct, LaunchClosure>(p.get())),
    );
    __thread_execute::<LaunchClosure>(p.get(), rt::zeroed!(IntegerSequence0_3));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn construct_from_run_closure(this: *mut Self, __f: *mut HarnessRunClosure) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleRunClosure,
            p = UniquePtrThreadStructUniquePtrTupleRunClosure::with_p(rt::new_at(
                rt::operator_new(size_of::<tuple_2<UniquePtrThreadStruct, HarnessRunClosure>>())
                    as *mut tuple_2<UniquePtrThreadStruct, HarnessRunClosure>,
                tuple_2::<UniquePtrThreadStruct, HarnessRunClosure>::with_u_thread_struct(&raw mut tsp, __f)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleRunClosure::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn construct_from_launch_closure(this: *mut Self, __f: *mut LaunchClosure) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleLaunchClosure,
            p = UniquePtrThreadStructUniquePtrTupleLaunchClosure::with_p(rt::new_at(
                rt::operator_new(size_of::<tuple_2<UniquePtrThreadStruct, LaunchClosure>>())
                    as *mut tuple_2<UniquePtrThreadStruct, LaunchClosure>,
                tuple_2::<UniquePtrThreadStruct, LaunchClosure>::with_u_thread_struct(&raw mut tsp, __f)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy_2), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleLaunchClosure::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
