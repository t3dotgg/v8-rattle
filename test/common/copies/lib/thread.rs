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
use crate::lib::memory::{UniquePtrThreadStruct, UniquePtrThreadStructUniquePtrTupleFn};
use crate::lib::mutex::mutex;
use crate::lib::thread::{__libcpp_thread_create, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::tuple::{TupleFnThreadStruct, get_0_ptr, get_1_ptr, get_2_ptr, get_3_ptr, get_4_tuple_ref_3, get_5};
use crate::lib::type_traits::__invoke_12;
use crate::src::copies::lib::utility::IntegerSequence0_1_2_3;
use crate::third_party::wasm_api::wasm::{Engine, Shared};

#[inline]
pub unsafe fn __thread_execute(__t: *mut TupleFnThreadStruct, p2: IntegerSequence0_1_2_3) {
    __invoke_12::<Engine, *mut Shared, *mut mutex, i32>(
        *get_1_ptr::<
            UniquePtrThreadStruct,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_2_ptr::<
            UniquePtrThreadStruct,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_3_ptr::<
            UniquePtrThreadStruct,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_4_tuple_ref_3::<
            UniquePtrThreadStruct,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_5::<
            UniquePtrThreadStruct,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
    );
}

pub unsafe fn __thread_proxy(__vp: *mut rt::c_void) -> *mut rt::c_void {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(
        UniquePtrThreadStructUniquePtrTupleFn,
        p = UniquePtrThreadStructUniquePtrTupleFn::with_p(__vp as *mut TupleFnThreadStruct)
    );
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        UniquePtrThreadStruct::release(get_0_ptr::<
            UniquePtrThreadStruct,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(p.get())),
    );
    __thread_execute(p.get(), rt::zeroed!(IntegerSequence0_1_2_3));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn construct_fn(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __args: *mut *mut Engine,
        __args_3: *mut *mut Shared,
        __args_4: *mut *mut mutex,
        __args_5: *mut i32,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(UniquePtrThreadStruct, tsp = UniquePtrThreadStruct::with_p(p_2));
        rt::scoped!(
            UniquePtrThreadStructUniquePtrTupleFn,
            p = UniquePtrThreadStructUniquePtrTupleFn::with_p(rt::new_at(
                rt::operator_new(size_of::<TupleFnThreadStruct>()) as *mut TupleFnThreadStruct,
                TupleFnThreadStruct::new_0_thread_struct(&raw mut tsp, __f, __args, __args_3, __args_4, __args_5)
            ))
        );
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            UniquePtrThreadStructUniquePtrTupleFn::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
