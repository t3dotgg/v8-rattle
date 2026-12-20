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

use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::thread::__thread_struct;
use crate::lib::tuple::{
    TupleImplFnFunction, TupleLeafThreadStruct, TupleThreadStructFnFunction, __forward_args, __tuple_leaf,
};

impl __tuple_leaf<1, function<*const __policy_storage, i32>> {
    #[inline]
    pub unsafe fn destroy_fn_function(this: *mut Self) {
        function::<*const __policy_storage, i32>::destroy_fn(&raw mut (*this).__value);
    }

    #[inline]
    pub unsafe fn with_t_fn(__t: *const function<*const __policy_storage, i32>) -> Self {
        Self { __value: function::<*const __policy_storage, i32>::new_copy_fn(__t) }
    }
}

impl TupleImplFnFunction {
    #[inline]
    pub unsafe fn destroy_fn_function(this: *mut Self) {
        __tuple_leaf::<1, function<*const __policy_storage, i32>>::destroy_fn_function(
            &raw mut (*this).base___tuple_leaf_,
        );
        TupleLeafThreadStruct::destroy_thread_struct(this as *mut TupleLeafThreadStruct);
    }

    #[inline]
    pub unsafe fn with___forward_args_fn(
        p1: __forward_args,
        __args: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __args_2: *const function<*const __policy_storage, i32>,
        __args_3: *mut i32,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_t_2::<
                *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
            >(__args),
            base___tuple_leaf_: __tuple_leaf::<1, function<*const __policy_storage, i32>>::with_t_fn(__args_2),
            base___tuple_leaf__: __tuple_leaf::<2, i32>::with_t(*__args_3),
        }
    }
}

impl TupleThreadStructFnFunction {
    #[inline]
    pub unsafe fn destroy_fn_function(this: *mut Self) {
        TupleImplFnFunction::destroy_fn_function(&raw mut (*this).__base);
    }

    #[inline]
    pub unsafe fn with_3_u_fn(
        __u: *mut unique_ptr<__thread_struct, default_delete<__thread_struct>>,
        __u_2: *const function<*const __policy_storage, i32>,
        __u_3: *mut i32,
    ) -> Self {
        Self { __base: TupleImplFnFunction::with___forward_args_fn(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}
