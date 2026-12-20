//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::src::d8::copies::lib::__utility::pair::{op_cmp_string_879d, pair_string_Counter_ptr};

impl __less {
    #[inline]
    pub unsafe fn call_e7a7(
        self,
        __lhs: *const pair_string_Counter_ptr,
        __rhs: *const pair_string_Counter_ptr,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_string_879d(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }
}
