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
use crate::lib::__utility::integer_sequence::{__Cr_integer_sequence_10923, __Cr_integer_sequence_b668b};
use crate::lib::array::{array_Global_Object_10, array_Local_Value_10, array_Local_Value_3};

impl array_Global_Object_10 {
    #[inline]
    pub unsafe fn __Cr_new_b099d() -> Self {
        let mut this = Self { __elems_: [rt::zeroed!(Global<Object>); 10] };
        rt::construct_array(&raw mut this.__elems_ as *mut Global<Object>, rt::len(&raw const this.__elems_), |e_1| {
            *e_1 = Global::<Object>::new()
        });
        this
    }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_Local_Value_10_0_d0f6(
    __arr: *mut [Local<Value>; 10],
    p2: __Cr_integer_sequence_10923<usize>,
) -> array_Local_Value_10 {
    array_Local_Value_10 {
        __elems_: [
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
pub unsafe fn __to_array_rvalue_impl_Local_Value_3_0_1_2(
    __arr: *mut [Local<Value>; 3],
    p2: __Cr_integer_sequence_b668b<usize>,
) -> array_Local_Value_3 {
    array_Local_Value_3 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn to_array_Local_Value_10(__arr: *mut [Local<Value>; 10]) -> array_Local_Value_10 {
    __to_array_rvalue_impl_Local_Value_10_0_d0f6(__arr, rt::zeroed!(__Cr_integer_sequence_10923<usize>))
}

#[inline]
pub unsafe fn to_array_Local_Value_3(__arr: *mut [Local<Value>; 3]) -> array_Local_Value_3 {
    __to_array_rvalue_impl_Local_Value_3_0_1_2(__arr, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}
