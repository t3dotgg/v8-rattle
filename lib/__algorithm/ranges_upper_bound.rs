//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_upper_bound.h

use crate::lib::__functional::ranges_operations::less;
use crate::lib::__ranges::access::{begin, end};
use crate::src::base::vector::Vector_const_LoopInfo;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::copies::lib::__algorithm::lower_bound::__lower_bound__RangeAlgPolicy_bc35;
use crate::src::copies::lib::__functional::invoke::invoke_less_ref_i32_ref_i32_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __upper_bound {
    pub _empty: u8,
}

impl __upper_bound {
    #[inline]
    pub unsafe fn call_7e34(
        self,
        __r: Vector_const_LoopInfo,
        __value: *const i32,
        mut __comp: less,
        mut __proj: rt::MemberFn,
    ) -> *const LoopInfo {
        let mut comp_lhs_rhs_swapped = __upper_bound_call_7e34_Lambda { __comp: &raw mut __comp };
        __lower_bound__RangeAlgPolicy_bc35(
            begin.call_Vector_const_LoopInfo_ref(__r),
            end.call_Vector_const_LoopInfo_ref(__r),
            __value,
            &raw mut comp_lhs_rhs_swapped,
            &raw mut __proj,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __upper_bound_call_7e34_Lambda {
    pub __comp: *mut less,
}

impl __upper_bound_call_7e34_Lambda {
    #[inline]
    pub unsafe fn call_i32_i32(this: *const Self, __lhs: i32, __rhs: i32) -> bool {
        !invoke_less_ref_i32_ref_i32_ref(*(*this).__comp, __rhs, __lhs)
    }
}

pub const upper_bound: __upper_bound = __upper_bound { _empty: 0 };
