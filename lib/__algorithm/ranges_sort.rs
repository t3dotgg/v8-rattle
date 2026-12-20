//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/ranges_sort.h

use crate::lib::__algorithm::make_projected::{__make_projected_greater_i32_identity_0, __make_projected_less_member_0};
use crate::lib::__algorithm::sort::{__sort_impl__RangeAlgPolicy_cc0f, __sort_impl__RangeAlgPolicy_f8e1};
use crate::lib::__functional::identity::identity;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__iterator::next::next;
use crate::lib::__ranges::access::{begin, end};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::copies::lib::__functional::operations::greater_i32;
use crate::src::zone::zone_containers::{IntVector, internal_ZoneVector_LoopInfo_d2fd3};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __sort {
    pub _empty: u8,
}

impl __sort {
    #[inline]
    pub unsafe fn __sort_fn_impl_i32_ptr_i32_ptr_2fdf(
        __first: *mut i32,
        __last: *mut i32,
        __comp: *mut greater_i32,
        __proj: *mut identity,
    ) -> *mut i32 {
        let last_iter: *mut i32 = next.call_i32_ptr_i32_ptr(__first, __last);
        let projected_comp: *mut greater_i32 = __make_projected_greater_i32_identity_0(__comp, *__proj);
        __sort_impl__RangeAlgPolicy_cc0f(__first, last_iter, projected_comp);
        last_iter
    }

    #[inline]
    pub unsafe fn __sort_fn_impl_LoopInfo_ptr_8d2f(
        __first: *mut LoopInfo,
        __last: *mut LoopInfo,
        __comp: *mut less,
        __proj: *mut rt::MemberFn,
    ) -> *mut LoopInfo {
        let last_iter: *mut LoopInfo = next.call_LoopInfo_ptr_LoopInfo_ptr(__first, __last);
        let mut projected_comp = __make_projected_less_member_0(__comp, __proj);
        __sort_impl__RangeAlgPolicy_f8e1(__first, last_iter, &raw mut projected_comp);
        last_iter
    }

    #[inline]
    pub unsafe fn call_IntVector_ref_a983(
        self,
        __r: *mut IntVector,
        mut __comp: greater_i32,
        mut __proj: identity,
    ) -> *mut i32 {
        Self::__sort_fn_impl_i32_ptr_i32_ptr_2fdf(
            begin.call_IntVector_ref(__r),
            end.call_IntVector_ref(__r),
            &raw mut __comp,
            &raw mut __proj,
        )
    }

    #[inline]
    pub unsafe fn call_5ae1(
        self,
        __r: *mut internal_ZoneVector_LoopInfo_d2fd3,
        mut __comp: less,
        mut __proj: rt::MemberFn,
    ) -> *mut LoopInfo {
        Self::__sort_fn_impl_LoopInfo_ptr_8d2f(
            begin.call_ZoneVector_LoopInfo_ref(__r),
            end.call_ZoneVector_LoopInfo_ref(__r),
            &raw mut __comp,
            &raw mut __proj,
        )
    }
}

pub const sort: __sort = __sort { _empty: 0 };
