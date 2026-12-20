//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::__Cr_less_8c751;
use crate::lib::__utility::default_three_way_comparator::__default_three_way_comparator_64ee;
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_compare_result, __lazy_compare_result_less_SourceId_SourceId_SourceId,
    __lazy_compare_result_less_fn_fn, __lazy_synth_three_way_comparator_less_251b,
};
use crate::lib::__utility::pair::pair;
use crate::src::torque::declarable::TorqueMacro;
use crate::src::torque::global_context::CppInclude;
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Type, TypeLess};

impl __lazy_compare_result_less_SourceId_SourceId_SourceId {
    #[inline]
    pub unsafe fn __Cr___less_const_9da62(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_SourceId_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_181bf(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_SourceId_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_fn_fn {
    #[inline]
    pub unsafe fn __Cr___less_const_3b031(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_fn_ref_fn_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_4a96c(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_fn_ref_fn_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, CppInclude> {
    #[inline]
    pub unsafe fn __Cr___less_const_6594b(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_CppInclude_ref_CppInclude_ref((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_39884(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_CppInclude_ref_CppInclude_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, DefinitionLocation> {
    #[inline]
    pub unsafe fn __Cr___less_const_bade6(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_4b02((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_91a12(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_4b02((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, SourceId> {
    #[inline]
    pub unsafe fn __Cr___less_const_77c24(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_SourceId_ref_SourceId_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_96baf(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_SourceId_ref_SourceId_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> {
    #[inline]
    pub unsafe fn __Cr___less_const_2c2f5(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_94f44(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<TypeLess, *const Type> {
    #[inline]
    pub unsafe fn __Cr___less_const_8de10(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_9b087(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_synth_three_way_comparator_less_251b {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_pair_TorqueMacro_ptr_SourceId_ref(
        __lhs: pair<*mut TorqueMacro, SourceId>,
        __rhs: pair<*mut TorqueMacro, SourceId>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_ea652(
            __default_three_way_comparator_64ee::call_pair_TorqueMacro_ptr_SourceId_ref(__lhs, __rhs),
        )
    }
}
