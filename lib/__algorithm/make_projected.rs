//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/make_projected.h

use crate::lib::__functional::identity::identity;
use crate::lib::__functional::operations::greater;
use crate::lib::__functional::ranges_operations::less;
use crate::lib::__type_traits::invoke::__invoke_less_ref;
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::copies::lib::__type_traits::invoke::__Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_d0675;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _ProjectedPred_less_member {
    /// Can be a unary or a binary predicate.
    pub __pred: *mut less,
    pub __proj: *mut rt::MemberFn,
}

impl _ProjectedPred_less_member {
    #[inline]
    pub unsafe fn new(__pred_arg: *mut less, __proj_arg: *mut rt::MemberFn) -> Self {
        Self { __pred: __pred_arg, __proj: __proj_arg }
    }

    #[inline]
    pub unsafe fn call_LoopInfo_ref_LoopInfo_ref(
        this: *const Self,
        __lhs: *mut LoopInfo,
        __rhs: *mut LoopInfo,
    ) -> bool {
        let p_1 = (*this).__pred;
        let a_2 = __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_d0675((*this).__proj, __lhs);
        let a_3 = __Cr___invoke_member_ref_LoopInfo_ref_member_ref_LoopInfo_ref_88_d0675((*this).__proj, __rhs);
        __invoke_less_ref(*p_1, a_2, a_3)
    }
}

#[inline]
pub unsafe fn __make_projected_less_member_0(
    __pred: *mut less,
    __proj: *mut rt::MemberFn,
) -> _ProjectedPred_less_member {
    _ProjectedPred_less_member::new(__pred, __proj)
}

/// Avoid creating the functor and just use the pristine comparator -- for certain algorithms, this would enable
/// optimizations that rely on the type of the comparator. Additionally, this results in less layers of indirection in
/// the call stack when the comparator is invoked, even in an unoptimized build.
#[inline]
pub unsafe fn __make_projected_greater_i32_identity_0(__pred: *mut greater<i32>, p2: identity) -> *mut greater<i32> {
    __pred
}
