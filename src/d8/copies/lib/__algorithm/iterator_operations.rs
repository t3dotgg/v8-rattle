//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::src::d8::copies::lib::__algorithm::iter_swap::iter_swap_1f27;
use crate::src::d8::copies::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::src::d8::copies::lib::__utility::pair::pair_string_Counter_ptr;
use crate::src::d8::copies::lib::tuple::tuple_Global_Promise_67ea;

impl _IterOps__ClassicAlgPolicy {
    // iter_move
    #[inline]
    pub unsafe fn __iter_move_8a3b(__i: *mut pair_string_Counter_ptr) -> *mut pair_string_Counter_ptr { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_string_Counter_ptr_ptr_0(
        __i: *mut pair_string_Counter_ptr,
    ) -> *mut pair_string_Counter_ptr {
        __i
    }

    #[inline]
    pub unsafe fn __iter_move_1f23(__i: *mut tuple_Global_Promise_67ea) -> *mut tuple_Global_Promise_67ea { __i }

    #[inline]
    pub unsafe fn __iter_move_9551(__i: *mut unique_ptr_SerializationData) -> *mut unique_ptr_SerializationData { __i }

    // iter_swap
    #[inline]
    pub unsafe fn iter_swap_25cf(__a: *mut pair_string_Counter_ptr, __b: *mut pair_string_Counter_ptr) {
        iter_swap_1f27(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_bdff(__a: *mut pair_string_Counter_ptr, __b: *mut pair_string_Counter_ptr) {
        iter_swap_1f27(__a, __b);
    }

    // next
    #[inline]
    pub unsafe fn next_pair_string_Counter_ptr_ptr(
        p1: *mut pair_string_Counter_ptr,
        __last: *mut pair_string_Counter_ptr,
    ) -> *mut pair_string_Counter_ptr {
        __last
    }
}
