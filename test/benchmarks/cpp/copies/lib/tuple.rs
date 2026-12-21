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
use rt::{Place as _, Ptr, Text as _};

impl __tuple_leaf<1, function<*const __policy_storage, i32>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.__value.destroy_fn(); }

    #[inline]
    pub unsafe fn with_value_fn(__t: Ptr<function<*const __policy_storage, i32>>) -> Self {
        Self { __value: function::<*const __policy_storage, i32>::new_copy_fn(__t) }
    }
}

impl TupleImplFnFunction {
    #[inline]
    pub unsafe fn destroy_thread_struct(&self) {
        self.base___tuple_leaf_.destroy();
        TupleLeafThreadStruct::destroy(self);
    }

    #[inline]
    pub unsafe fn with___forward_args_fn(
        p1: __forward_args,
        __args: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __args_2: Ptr<function<*const __policy_storage, i32>>,
        __args_3: Ptr<i32>,
    ) -> Self {
        Self {
            base___tuple_leaf: TupleLeafThreadStruct::with_value_2(__args),
            base___tuple_leaf_: __tuple_leaf::<1, function<*const __policy_storage, i32>>::with_value_fn(__args_2),
            base___tuple_leaf__: __tuple_leaf::with_value(*__args_3),
        }
    }
}

impl TupleThreadStructFnFunction {
    #[inline]
    pub unsafe fn with_3_values_0_fn(
        __u: Ptr<unique_ptr<__thread_struct, default_delete<__thread_struct>>>,
        __u_2: Ptr<function<*const __policy_storage, i32>>,
        __u_3: Ptr<i32>,
    ) -> Self {
        Self { __base: TupleImplFnFunction::with___forward_args_fn(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}
