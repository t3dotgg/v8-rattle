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

impl TupleImplFnThreadStruct {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleLeafThreadStruct::destroy_thread_struct(this as *mut TupleLeafThreadStruct);
    }

    #[inline]
    pub unsafe fn new_thread_struct(
        p1: __forward_args,
        __args: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __args_2: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __args_3: *mut *mut Engine,
        __args_4: *mut *mut Shared,
        __args_5: *mut *mut mutex,
        __args_6: *mut i32,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_t_2::<
                *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            >(__args),
            base___tuple_leaf_: TupleLeafFn1::with_t(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, *mut Engine>::with_t(*__args_3),
            base___tuple_leaf___: __tuple_leaf::<3, *mut Shared>::with_t(*__args_4),
            base___tuple_leaf____: __tuple_leaf::<4, *mut mutex>::with_t(*__args_5),
            base___tuple_leaf_____: __tuple_leaf::<5, i32>::with_t(*__args_6),
        }
    }
}

impl TupleThreadStructFn {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TupleImplFnThreadStruct::destroy(&raw mut (*this).__base); }

    #[inline]
    pub unsafe fn new_0_thread_struct(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: Option<unsafe fn(*mut Engine, *mut Shared, *mut mutex, i32)>,
        __u_3: *mut *mut Engine,
        __u_4: *mut *mut Shared,
        __u_5: *mut *mut mutex,
        __u_6: *mut i32,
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
