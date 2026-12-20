//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/set_union.h

use crate::experimental::redline::copies::lib::__algorithm::copy::__copy_017a;
use crate::lib::__algorithm::comp::__less;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_u32_ptr, op_eq___wrap_iter_u32_ptr_ref};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __set_union_result_f43d {
    pub __in1_: __wrap_iter_u32_ptr,
    pub __in2_: __wrap_iter_u32_ptr,
    pub __out_: back_insert_iterator_vector_u32,
}

impl __set_union_result_f43d {
    #[inline]
    pub unsafe fn new(
        __in_iter1: __wrap_iter_u32_ptr,
        __in_iter2: __wrap_iter_u32_ptr,
        __out_iter: back_insert_iterator_vector_u32,
    ) -> Self {
        Self { __in1_: __in_iter1, __in2_: __in_iter2, __out_: __out_iter }
    }
}

#[inline]
pub unsafe fn __set_union___less_ref_ee16(
    mut __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    mut __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    mut __result: back_insert_iterator_vector_u32,
    __comp: *mut __less,
) -> __set_union_result_f43d {
    while !op_eq___wrap_iter_u32_ptr_ref(__first1, __last1) {
        if op_eq___wrap_iter_u32_ptr_ref(__first2, __last2) {
            let ret1 = __copy_017a(__first1, __last1, __result);
            return __set_union_result_f43d::new(ret1.__in_, __first2, ret1.__out_);
        }
        if (*__comp).call_u32_u32(*__first2.op_deref(), *__first1.op_deref()) {
            back_insert_iterator_vector_u32::op_assign(
                back_insert_iterator_vector_u32::op_deref(&raw mut __result),
                __first2.op_deref(),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut __first2);
        } else {
            if !(*__comp).call_u32_u32(*__first1.op_deref(), *__first2.op_deref()) {
                __wrap_iter_u32_ptr::op_inc(&raw mut __first2);
            }
            back_insert_iterator_vector_u32::op_assign(
                back_insert_iterator_vector_u32::op_deref(&raw mut __result),
                __first1.op_deref(),
            );
            __wrap_iter_u32_ptr::op_inc(&raw mut __first1);
        }
    }
    let ret2 = __copy_017a(__first2, __last2, __result);
    __set_union_result_f43d::new(__first1, ret2.__in_, ret2.__out_)
}

#[inline]
pub unsafe fn set_union_416d(
    __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    __result: back_insert_iterator_vector_u32,
    mut __comp: __less,
) -> back_insert_iterator_vector_u32 {
    __set_union___less_ref_ee16(__first1, __last1, __first2, __last2, __result, &raw mut __comp).__out_
}

#[inline]
pub unsafe fn set_union_fc96(
    __first1: __wrap_iter_u32_ptr,
    __last1: __wrap_iter_u32_ptr,
    __first2: __wrap_iter_u32_ptr,
    __last2: __wrap_iter_u32_ptr,
    __result: back_insert_iterator_vector_u32,
) -> back_insert_iterator_vector_u32 {
    set_union_416d(__first1, __last1, __first2, __last2, __result, rt::zeroed!(__less))
}
