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

use crate::imports::{__thread_local_data, __throw_system_error, construct_14};
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{UniquePtrThreadStruct, UniquePtrThreadStructUniquePtrTupleFnFunction};
use crate::lib::thread::{__libcpp_thread_create, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::tuple::{TupleFnFunction, get_0_3, get_1_2, get_2_2};
use crate::lib::type_traits::__invoke_18;
use crate::lib::utility::IntegerSequence0_1;

#[inline]
pub unsafe fn __thread_execute(__t: *mut TupleFnFunction, p2: IntegerSequence0_1) {
    __invoke_18::<function<*const __policy_storage, i32>, i32, ()>(
        get_1_2::<UniquePtrThreadStruct, function<*const __policy_storage, i32>, i32>(__t),
        *get_2_2::<UniquePtrThreadStruct, function<*const __policy_storage, i32>, i32>(__t),
    );
}

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleFnFunction,
        p = UniquePtrThreadStructUniquePtrTupleFnFunction::with_p(__vp as *mut TupleFnFunction)
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_3::<UniquePtrThreadStruct, function<*const __policy_storage, i32>, i32>(
            p.get(),
        )),
    );
    __thread_execute(p.get(), rt::zeroed!(IntegerSequence0_1));
    std::ptr::null_mut::<rt::c_void>()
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
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleFnFunction,
            p = UniquePtrThreadStructUniquePtrTupleFnFunction::with_p(rt::new_at(
                rt::operator_new(size_of::<TupleFnFunction>()) as *mut TupleFnFunction,
                TupleFnFunction::with_u_fn(&raw mut tsp, __f, __args)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleFnFunction::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
