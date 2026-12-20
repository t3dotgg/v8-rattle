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
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::mutex::mutex;
use crate::lib::thread::{__libcpp_thread_create, __thread_specific_ptr, __thread_struct, thread};
use crate::lib::tuple::{
    TupleThreadStructFn, get_mut_0_ptr, get_mut_1_ptr, get_mut_2_ptr, get_mut_3_ptr, get_mut_4_ptr, get_mut_5_2,
};
use crate::lib::type_traits::__invoke_12;
use crate::src::copies::lib::utility::__integer_sequence_5;
use crate::third_party::wasm_api::wasm::{Engine, Shared};

#[inline]
pub unsafe fn __thread_execute(__t: *mut TupleThreadStructFn, p2: __integer_sequence_5) {
    __invoke_12::<Engine, *mut Shared, *mut mutex, i32>(
        *get_mut_1_ptr::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_mut_2_ptr::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_mut_3_ptr::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_mut_4_ptr::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(__t),
        *get_mut_5_2::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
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
    rt::scoped!(unique_ptr<TupleThreadStructFn, default_delete<TupleThreadStructFn>>, p = unique_ptr::<TupleThreadStructFn, default_delete<TupleThreadStructFn>>::with_p(__vp as *mut TupleThreadStructFn));
    __thread_specific_ptr::set_pointer(
        __thread_local_data(),
        unique_ptr::<__thread_struct, default_delete<__thread_struct>>::release(get_mut_0_ptr::<
            unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
            *mut Engine,
            *mut Shared,
            mutex,
            i32,
        >(p.get())),
    );
    __thread_execute(p.get(), rt::zeroed!(__integer_sequence_5));
    std::ptr::null_mut::<rt::c_void>()
}

impl thread {
    #[inline]
    pub unsafe fn construct_fn(
        this: *mut Self,
        __f: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __args: *mut *mut Engine,
        __args_2: *mut *mut Shared,
        __args_3: *mut *mut mutex,
        __args_4: *mut i32,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()) as *mut __thread_struct;
        construct_14(p_2);
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_p(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructFn, default_delete<TupleThreadStructFn>>, p = unique_ptr::<TupleThreadStructFn, default_delete<TupleThreadStructFn>>::with_p(rt::new_at(rt::operator_new(size_of::<TupleThreadStructFn>()) as *mut TupleThreadStructFn, TupleThreadStructFn::new_0_thread_struct(&raw mut tsp, __f, __args, __args_2, __args_3, __args_4))));
        let ec = __libcpp_thread_create(&raw mut (*this).__t, Some(__thread_proxy), p.get() as *mut rt::c_void);
        if ec == 0 {
            unique_ptr::<TupleThreadStructFn, default_delete<TupleThreadStructFn>>::release(&raw mut p);
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
