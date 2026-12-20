// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_value::Value;
use crate::lib::array::{ArrayObjectGlobal, ArrayValue10, ArrayValue3};
use crate::lib::utility::{IntegerSequence0_2_3, integer_sequence_2};

impl ArrayObjectGlobal {
    #[inline]
    pub unsafe fn new_object() -> Self {
        let mut this = Self { __elems: [rt::zeroed!(Global<Object>); 10] };
        rt::construct_array(&raw mut this.__elems as *mut Global<Object>, rt::len(&raw const this.__elems), |e_1| {
            *e_1 = Global::<Object>::new()
        });
        this
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_10(
    __arr: *mut [Local<Value>; 10],
    p2: IntegerSequence0_2_3<usize>,
) -> ArrayValue10 {
    ArrayValue10 {
        __elems: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
            (*__arr)[9],
        ],
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_3(__arr: *mut [Local<Value>; 3], p2: integer_sequence_2<usize>) -> ArrayValue3 {
    ArrayValue3 { __elems: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn to_array(__arr: *mut [Local<Value>; 10]) -> ArrayValue10 {
    __to_array_rvalue_impl_10(__arr, rt::zeroed!(IntegerSequence0_2_3<usize>))
}
