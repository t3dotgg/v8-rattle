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
use crate::lib::__utility::default_three_way_comparator::__Cr___default_three_way_comparator_51a15;
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_compare_result, __lazy_synth_three_way_comparator_less_f32_f32,
    __lazy_synth_three_way_comparator_less_i16_i16, __lazy_synth_three_way_comparator_less_i64_i64,
    __lazy_synth_three_way_comparator_less_i8_i8, __lazy_synth_three_way_comparator_less_u64_u64,
};
use crate::lib::string::string;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

impl __lazy_compare_result<Prefilter_LengthThenLex, string> {
    #[inline]
    pub unsafe fn __Cr___less_const_55cad(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_7cf7e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<RuneRangeLess, RuneRange> {
    #[inline]
    pub unsafe fn __Cr___less_const_f2e3e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_56769(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, InterpreterState_Key> {
    #[inline]
    pub unsafe fn __Cr___less_const_8addc(this: *const Self) -> bool {
        let result = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_4fb3e(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_347e7(this: *const Self) -> bool {
        let result = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_4fb3e(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<CompareOperandModuloType, InstructionOperand> {
    #[inline]
    pub unsafe fn __Cr___less_const_0208d(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_8f332(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<PositionTableEntryComparer, PositionTableEntry> {
    #[inline]
    pub unsafe fn __Cr___less_const_5d344(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_a8790(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_synth_three_way_comparator_less_f32_f32 {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_f32_ref(__lhs: f32, __rhs: f32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<f32>::call_f32(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_i64_i64 {
    #[inline]
    pub unsafe fn call_i64_ref(__lhs: i64, __rhs: i64) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<i64>::call_i64(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_i16_i16 {
    #[inline]
    pub unsafe fn call_i16_ref(__lhs: i16, __rhs: i16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<i16>::call_i16(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_i8_i8 {
    #[inline]
    pub unsafe fn call_i8_ref(__lhs: i8, __rhs: i8) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<i8>::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u64_u64 {
    #[inline]
    pub unsafe fn call_u64_ref(__lhs: u64, __rhs: u64) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<u64>::call_u64(
            __lhs, __rhs,
        ))
    }
}
