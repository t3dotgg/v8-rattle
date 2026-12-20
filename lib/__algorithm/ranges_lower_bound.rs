//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_lower_bound.h

use crate::lib::__algorithm::lower_bound::{__lower_bound__RangeAlgPolicy_2f20, __lower_bound__RangeAlgPolicy_f834};
use crate::lib::__functional::operations::__Cr_less_8c751;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__ranges::access::{begin, end};
use crate::lib::__ranges::iota_view::{iota_view_i32_i32, iota_view_i32_i32___iterator};
use crate::src::base::vector::base_Vector_d161b;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::objects::transitions::TransitionArray_BinarySearchName_Lambda;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lower_bound {
    pub _empty: u8,
}

impl __lower_bound {
    #[inline]
    pub unsafe fn call_431b(
        self,
        __r: base_Vector_d161b<LoopInfo>,
        __value: *const i32,
        mut __comp: less,
        mut __proj: rt::MemberFn,
    ) -> *const LoopInfo {
        __lower_bound__RangeAlgPolicy_2f20(
            begin.call_Vector_const_LoopInfo_ref(__r),
            end.call_Vector_const_LoopInfo_ref(__r),
            __value,
            &raw mut __comp,
            &raw mut __proj,
        )
    }

    #[inline]
    pub unsafe fn call_2ca2(
        self,
        __r: iota_view_i32_i32,
        __value: *const u32,
        mut __comp: __Cr_less_8c751,
        mut __proj: TransitionArray_BinarySearchName_Lambda,
    ) -> iota_view_i32_i32___iterator {
        __lower_bound__RangeAlgPolicy_f834(
            begin.call_iota_view_i32_i32_ref(__r),
            end.call_iota_view_i32_i32_ref(__r),
            __value,
            &raw mut __comp,
            &raw mut __proj,
        )
    }
}

pub const lower_bound: __lower_bound = __lower_bound { _empty: 0 };
