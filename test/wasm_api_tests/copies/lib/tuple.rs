// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::mutex::mutex;
use crate::lib::thread::__thread_struct;
use crate::lib::tuple::{
    TupleImplFnThreadStruct, TupleLeafFn1, TupleLeafThreadStruct, TupleThreadStructFn, __forward_args, __tuple_leaf,
};
use crate::third_party::wasm_api::wasm::{Engine, Shared};
use rt::{Place as _, Ptr, Text as _};

impl TupleImplFnThreadStruct {
    #[inline]
    pub unsafe fn destroy(&self) { TupleLeafThreadStruct::destroy(self); }

    #[inline]
    pub unsafe fn new_thread_struct(
        p1: __forward_args,
        __args: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __args_2: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __args_3: Ptr<Ptr<Engine>>,
        __args_4: Ptr<Ptr<Shared>>,
        __args_5: Ptr<Ptr<mutex>>,
        __args_6: Ptr<i32>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_value_2(__args),
            base___tuple_leaf_: TupleLeafFn1::with_value(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(*__args_3),
            base___tuple_leaf___: __tuple_leaf::with_value(*__args_4),
            base___tuple_leaf____: __tuple_leaf::with_value(*__args_5),
            base___tuple_leaf_____: __tuple_leaf::with_value(*__args_6),
        }
    }
}

impl TupleThreadStructFn {
    #[inline]
    pub unsafe fn destroy(&self) { self.__base.destroy(); }

    #[inline]
    pub unsafe fn new_0_thread_struct(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __u_3: Ptr<Ptr<Engine>>,
        __u_4: Ptr<Ptr<Shared>>,
        __u_5: Ptr<Ptr<mutex>>,
        __u_6: Ptr<i32>,
    ) -> Self {
        Self {
            __base: TupleImplFnThreadStruct::new_thread_struct(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
                __u_4,
                __u_5,
                __u_6,
            ),
        }
    }
}
