//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__algorithm::comp::{__Cr___less_9257e, __equal_to};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6};
use crate::lib::string::{basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref};
use crate::src::torque::types::Type;

impl __equal_to {
    #[inline]
    pub unsafe fn call_const_Type_ptr_const_Type_ptr(self, __x: *const Type, __y: *const Type) -> bool { __x == __y }
}

impl __Cr___less_9257e {
    #[inline]
    pub unsafe fn __Cr_call_string_string_string_ref_string_ref_const_42_610a3(
        self,
        __lhs: *const basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_bcef6(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}
