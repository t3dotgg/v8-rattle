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
use crate::lib::thread::{__libcpp_thread_create, __thread_struct, thread};
use crate::lib::tuple::{
    TupleThreadStructFn, get_mut_0_ptr, get_mut_1_ptr, get_mut_2_ptr, get_mut_3_ptr, get_mut_4_ptr, get_mut_5_2,
};
use crate::src::copies::lib::utility::__integer_sequence_5;
use crate::test_::wasm_api_tests::copies::lib::type_traits::__invoke;
use crate::third_party::wasm_api::wasm::{Engine, Shared};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __thread_execute(__t: Ptr<TupleThreadStructFn>, p2: __integer_sequence_5) {
    __invoke(*get_mut_1_ptr(__t), *get_mut_2_ptr(__t), *get_mut_3_ptr(__t), *get_mut_4_ptr(__t), *get_mut_5_2(__t));
}

pub unsafe fn __thread_proxy(__vp: Ptr<rt::c_void>) -> Ptr<rt::c_void> {
    // _Fp = tuple< unique_ptr<__thread_struct>, Functor, Args...>
    rt::scoped!(unique_ptr<TupleThreadStructFn, default_delete<TupleThreadStructFn>>, p = unique_ptr::<TupleThreadStructFn, default_delete<TupleThreadStructFn>>::with_ptr(__vp.cast()));
    (*__thread_local_data()).set_pointer(get_mut_0_ptr(p.get()).release());
    __thread_execute(p.get(), rt::zeroed!(__integer_sequence_5));
    Ptr::null()
}

pub unsafe fn __thread_proxy_plain(p0: *mut rt::c_void) -> *mut rt::c_void { __thread_proxy(Ptr::new(p0)).raw() }

impl thread {
    #[inline]
    pub unsafe fn construct_fn(
        &self,
        __f: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __args: Ptr<Ptr<Engine>>,
        __args_2: Ptr<Ptr<Shared>>,
        __args_3: Ptr<Ptr<mutex>>,
        __args_4: Ptr<i32>,
    ) {
        let p_2 = rt::operator_new(size_of::<__thread_struct>()).cast::<__thread_struct>();
        construct_14(p_2.raw());
        rt::scoped!(unique_ptr<__thread_struct, default_delete<__thread_struct>>, tsp = unique_ptr::<__thread_struct, default_delete<__thread_struct>>::with_ptr(p_2));
        rt::scoped!(unique_ptr<TupleThreadStructFn, default_delete<TupleThreadStructFn>>, p = unique_ptr::<TupleThreadStructFn, default_delete<TupleThreadStructFn>>::with_ptr(rt::new_at(rt::operator_new(size_of::<TupleThreadStructFn>()).cast::<TupleThreadStructFn>(), TupleThreadStructFn::new_0_thread_struct(tsp.p(), __f, __args, __args_2, __args_3, __args_4))));
        let ec = __libcpp_thread_create(self.__t.p(), Some(__thread_proxy_plain), p.get().cast());
        if ec == 0 {
            p.release();
        } else {
            __throw_system_error(ec, c"thread constructor failed".as_ptr());
        }
    }
}
