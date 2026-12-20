//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::lib::__functional::operations::less;
use crate::lib::__utility::lazy_synth_three_way_comparator::__eager_compare_result;
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::source_position_table::PositionTableEntry;
use crate::src::compiler::backend::instruction::{CompareOperandModuloType, InstructionOperand};
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__functional::operations::{less_HeapObjectHeader_ptr, less_Node_ptr};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::torque::copies::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_i8_array_string_15b43,
    __Cr___default_three_way_comparator_i8_array_string_77144,
    __Cr___default_three_way_comparator_i8_array_string_da422,
};
use crate::src::torque::copies::lib::__utility::lazy_synth_three_way_comparator::{
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8,
    __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a,
};
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::copies::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_i8_array_string_07c1f,
    __Cr___default_three_way_comparator_i8_array_string_2acd1,
    __Cr___default_three_way_comparator_i8_array_string_34079,
    __Cr___default_three_way_comparator_i8_array_string_425f7,
    __Cr___default_three_way_comparator_i8_array_string_4683e, __default_three_way_comparator_f32_f32,
    __default_three_way_comparator_i16_i16, __default_three_way_comparator_i64_i64,
    __default_three_way_comparator_i8_i8, __default_three_way_comparator_u16_u16,
    __default_three_way_comparator_u64_u64,
};
use crate::test_::unittests::interpreter::source_position_matcher::PositionTableEntryComparer;
use crate::test_::unittests::wasm::run_wasm_simd_unittest::ShuffleKey;
use crate::test_::unittests::zone::zone_vector_unittest::{CopyAssignable, MoveAssignable, NotAssignable};
use crate::third_party::re2::src::re2::prefilter::Prefilter_LengthThenLex;
use crate::third_party::re2::src::re2::regexp::{RuneRange, RuneRangeLess};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_LengthThenLex_string_string {
    pub __comp_: *const Prefilter_LengthThenLex,
    pub __lhs_: *const string,
    pub __rhs_: *const string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_RuneRangeLess_df6c {
    pub __comp_: *const RuneRangeLess,
    pub __lhs_: *const RuneRange,
    pub __rhs_: *const RuneRange,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_ea45 {
    pub __comp_: *const less_HeapObjectHeader_ptr,
    pub __lhs_: *const *mut HeapObjectHeader,
    pub __rhs_: *const *mut HeapObjectHeader,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47 {
    pub __comp_: *const less_Node_ptr,
    pub __lhs_: *const *mut Node,
    pub __rhs_: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce {
    pub __comp_: *const crate::test_::unittests::copies::lib::__functional::operations::less_Node_ptr,
    pub __lhs_: *const *mut crate::src::regexp::regexp_nodes::Node,
    pub __rhs_: *const *mut crate::src::regexp::regexp_nodes::Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_43ee {
    pub __comp_: *const less,
    pub __lhs_: *const *const CopyAssignable,
    pub __rhs_: *const *const CopyAssignable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_bcaf {
    pub __comp_: *const less,
    pub __lhs_: *const *const MoveAssignable,
    pub __rhs_: *const *const MoveAssignable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_5673 {
    pub __comp_: *const less,
    pub __lhs_: *const *const NotAssignable,
    pub __rhs_: *const *const NotAssignable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_BasePage_ptr_BasePage_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut BasePage,
    pub __rhs_: *const *mut BasePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_0e11 {
    pub __comp_: *const less,
    pub __lhs_: *const Isolate_UseCounterFeature,
    pub __rhs_: *const Isolate_UseCounterFeature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_8df6 {
    pub __comp_: *const less,
    pub __lhs_: *const MachineRepresentation,
    pub __rhs_: *const MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_7ab0 {
    pub __comp_: *const less,
    pub __lhs_: *const *mut NormalPage,
    pub __rhs_: *const *mut NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Key_Key {
    pub __comp_: *const less,
    pub __lhs_: *const InterpreterState_Key,
    pub __rhs_: *const InterpreterState_Key,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_Node_ptr_Node_ptr {
    pub __comp_: *const less,
    pub __lhs_: *const *mut crate::src::regexp::regexp_nodes::Node,
    pub __rhs_: *const *mut crate::src::regexp::regexp_nodes::Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_less_ShuffleKey_ShuffleKey {
    pub __comp_: *const less,
    pub __lhs_: *const ShuffleKey,
    pub __rhs_: *const ShuffleKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_1dce {
    pub __comp_: *const CompareOperandModuloType,
    pub __lhs_: *const InstructionOperand,
    pub __rhs_: *const InstructionOperand,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_compare_result_2779 {
    pub __comp_: *const PositionTableEntryComparer,
    pub __lhs_: *const PositionTableEntry,
    pub __rhs_: *const PositionTableEntry,
}

impl __lazy_compare_result_LengthThenLex_string_string {
    #[inline]
    pub unsafe fn new(__comp: *const Prefilter_LengthThenLex, __lhs: *const string, __rhs: *const string) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_RuneRangeLess_df6c {
    #[inline]
    pub unsafe fn new(__comp: *const RuneRangeLess, __lhs: *const RuneRange, __rhs: *const RuneRange) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_ea45 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less_HeapObjectHeader_ptr,
        __lhs: *const *mut HeapObjectHeader,
        __rhs: *const *mut HeapObjectHeader,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47 {
    #[inline]
    pub unsafe fn new(__comp: *const less_Node_ptr, __lhs: *const *mut Node, __rhs: *const *mut Node) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce {
    #[inline]
    pub unsafe fn new(
        __comp: *const crate::test_::unittests::copies::lib::__functional::operations::less_Node_ptr,
        __lhs: *const *mut crate::src::regexp::regexp_nodes::Node,
        __rhs: *const *mut crate::src::regexp::regexp_nodes::Node,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_43ee {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *const CopyAssignable,
        __rhs: *const *const CopyAssignable,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_bcaf {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *const MoveAssignable,
        __rhs: *const *const MoveAssignable,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_5673 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *const NotAssignable,
        __rhs: *const *const NotAssignable,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_BasePage_ptr_BasePage_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut BasePage, __rhs: *const *mut BasePage) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_0e11 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const Isolate_UseCounterFeature,
        __rhs: *const Isolate_UseCounterFeature,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_8df6 {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const MachineRepresentation,
        __rhs: *const MachineRepresentation,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_7ab0 {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const *mut NormalPage, __rhs: *const *mut NormalPage) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Key_Key {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const InterpreterState_Key,
        __rhs: *const InterpreterState_Key,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(
        __comp: *const less,
        __lhs: *const *mut crate::src::regexp::regexp_nodes::Node,
        __rhs: *const *mut crate::src::regexp::regexp_nodes::Node,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_less_ShuffleKey_ShuffleKey {
    #[inline]
    pub unsafe fn new(__comp: *const less, __lhs: *const ShuffleKey, __rhs: *const ShuffleKey) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_1dce {
    #[inline]
    pub unsafe fn new(
        __comp: *const CompareOperandModuloType,
        __lhs: *const InstructionOperand,
        __rhs: *const InstructionOperand,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_2779 {
    #[inline]
    pub unsafe fn new(
        __comp: *const PositionTableEntryComparer,
        __lhs: *const PositionTableEntry,
        __rhs: *const PositionTableEntry,
    ) -> Self {
        Self { __comp_: __comp, __lhs_: __lhs, __rhs_: __rhs }
    }
}

impl __lazy_compare_result_LengthThenLex_string_string {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_RuneRangeLess_df6c {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_ea45 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_43ee {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_68ef(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_bcaf {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_1c68(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_5673 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_bfe8(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_BasePage_ptr_BasePage_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_BasePage_ptr_ref_1cf7(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_0e11 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e69d(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_8df6 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_71c0(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_7ab0 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_3ae9(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_4fb3e(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_const_374_f751f(
                *(*this).__lhs_,
                *(*this).__rhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_ShuffleKey_ShuffleKey {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_ShuffleKey_ref_ShuffleKey_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_1dce {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_2779 {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }
}

impl __lazy_compare_result_LengthThenLex_string_string {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_RuneRangeLess_df6c {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_ea45 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_43ee {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_68ef(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_bcaf {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_1c68(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_5673 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_bfe8(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_BasePage_ptr_BasePage_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_BasePage_ptr_ref_1cf7(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_0e11 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_e69d(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_8df6 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_71c0(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_7ab0 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_3ae9(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_4fb3e(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_)
            .__Cr_call_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_Node_ptr_ref_const_374_f751f(
                *(*this).__rhs_,
                *(*this).__lhs_,
            );
        result
    }
}

impl __lazy_compare_result_less_ShuffleKey_ShuffleKey {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call_ShuffleKey_ref_ShuffleKey_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_1dce {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_2779 {
    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

// This class provides three way comparison between _LHS and _RHS as efficiently as possible. This can be specialized if
// a comparator only compares part of the object, potentially allowing an efficient three way comparison between the
// subobjects. The specialization should use the __lazy_synth_three_way_comparator for the subobjects to achieve this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_LengthThenLex_string_string {
    pub __comp_: *const Prefilter_LengthThenLex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_RuneRangeLess_775d {
    pub __comp_: *const RuneRangeLess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_746d {
    pub __comp_: *const less_HeapObjectHeader_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d {
    pub __comp_: *const less_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f {
    pub __comp_: *const crate::test_::unittests::copies::lib::__functional::operations::less_Node_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_fa59 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_14c9 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_62b7 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_BasePage_ptr_BasePage_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_82a2 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_ab7b {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_7ec4 {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Key_Key {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey {
    pub __comp_: *const less,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_a594 {
    pub __comp_: *const CompareOperandModuloType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_affc {
    pub __comp_: *const PositionTableEntryComparer,
}

impl __lazy_synth_three_way_comparator_LengthThenLex_string_string {
    #[inline]
    pub unsafe fn new(__comp: *const Prefilter_LengthThenLex) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_RuneRangeLess_775d {
    #[inline]
    pub unsafe fn new(__comp: *const RuneRangeLess) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_746d {
    #[inline]
    pub unsafe fn new(__comp: *const less_HeapObjectHeader_ptr) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d {
    #[inline]
    pub unsafe fn new(__comp: *const less_Node_ptr) -> Self { Self { __comp_: __comp } }
}

impl __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f {
    #[inline]
    pub unsafe fn new(
        __comp: *const crate::test_::unittests::copies::lib::__functional::operations::less_Node_ptr,
    ) -> Self {
        Self { __comp_: __comp }
    }
}

impl __lazy_synth_three_way_comparator_less_fa59 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_14c9 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_62b7 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_BasePage_ptr_BasePage_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_82a2 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_ab7b {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_7ec4 {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Key_Key {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey {
    #[inline]
    pub unsafe fn new(__comp: *const less) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_a594 {
    #[inline]
    pub unsafe fn new(__comp: *const CompareOperandModuloType) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_affc {
    #[inline]
    pub unsafe fn new(__comp: *const PositionTableEntryComparer) -> Self { Self { __comp_: __comp } }
}

impl __lazy_synth_three_way_comparator_LengthThenLex_string_string {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const string,
        __rhs: *const string,
    ) -> __lazy_compare_result_LengthThenLex_string_string {
        __lazy_compare_result_LengthThenLex_string_string::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_RuneRangeLess_775d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const RuneRange,
        __rhs: *const RuneRange,
    ) -> __lazy_compare_result_RuneRangeLess_df6c {
        __lazy_compare_result_RuneRangeLess_df6c::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_746d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut HeapObjectHeader,
        __rhs: *const *mut HeapObjectHeader,
    ) -> __lazy_compare_result_ea45 {
        __lazy_compare_result_ea45::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_4f11d {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut Node,
        __rhs: *const *mut Node,
    ) -> __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47 {
        __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_b9d47::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr_Node_ptr_c175f {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut crate::src::regexp::regexp_nodes::Node,
        __rhs: *const *mut crate::src::regexp::regexp_nodes::Node,
    ) -> __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce {
        __Cr___lazy_compare_result_less_Node_ptr_Node_ptr_Node_ptr_aecce::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_fa59 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const CopyAssignable,
        __rhs: *const *const CopyAssignable,
    ) -> __lazy_compare_result_less_43ee {
        __lazy_compare_result_less_43ee::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_14c9 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const MoveAssignable,
        __rhs: *const *const MoveAssignable,
    ) -> __lazy_compare_result_less_bcaf {
        __lazy_compare_result_less_bcaf::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_62b7 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *const NotAssignable,
        __rhs: *const *const NotAssignable,
    ) -> __lazy_compare_result_less_5673 {
        __lazy_compare_result_less_5673::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_BasePage_ptr_BasePage_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut BasePage,
        __rhs: *const *mut BasePage,
    ) -> __lazy_compare_result_less_BasePage_ptr_BasePage_ptr {
        __lazy_compare_result_less_BasePage_ptr_BasePage_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_82a2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const Isolate_UseCounterFeature,
        __rhs: *const Isolate_UseCounterFeature,
    ) -> __lazy_compare_result_less_0e11 {
        __lazy_compare_result_less_0e11::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_ab7b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const MachineRepresentation,
        __rhs: *const MachineRepresentation,
    ) -> __lazy_compare_result_less_8df6 {
        __lazy_compare_result_less_8df6::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_7ec4 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut NormalPage,
        __rhs: *const *mut NormalPage,
    ) -> __lazy_compare_result_less_7ab0 {
        __lazy_compare_result_less_7ab0::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Key_Key {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InterpreterState_Key,
        __rhs: *const InterpreterState_Key,
    ) -> __lazy_compare_result_less_Key_Key {
        __lazy_compare_result_less_Key_Key::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_Node_ptr_Node_ptr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const *mut crate::src::regexp::regexp_nodes::Node,
        __rhs: *const *mut crate::src::regexp::regexp_nodes::Node,
    ) -> __lazy_compare_result_less_Node_ptr_Node_ptr {
        __lazy_compare_result_less_Node_ptr_Node_ptr::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_less_ShuffleKey_ShuffleKey {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const ShuffleKey,
        __rhs: *const ShuffleKey,
    ) -> __lazy_compare_result_less_ShuffleKey_ShuffleKey {
        __lazy_compare_result_less_ShuffleKey_ShuffleKey::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_a594 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const InstructionOperand,
        __rhs: *const InstructionOperand,
    ) -> __lazy_compare_result_1dce {
        __lazy_compare_result_1dce::new((*this).__comp_, __lhs, __rhs)
    }
}

impl __lazy_synth_three_way_comparator_affc {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __lhs: *const PositionTableEntry,
        __rhs: *const PositionTableEntry,
    ) -> __lazy_compare_result_2779 {
        __lazy_compare_result_2779::new((*this).__comp_, __lhs, __rhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_f32_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i64_i64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i16_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_i8_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u64_u64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __lazy_synth_three_way_comparator_less_u16_u16 {
    pub _empty: u8,
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_9bada(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8 {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_47586(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60 {
    #[inline]
    pub unsafe fn __Cr_new_less_ref_32b17(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_f32_f32 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i64_i64 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i16_i16 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_i8_i8 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u64_u64 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __lazy_synth_three_way_comparator_less_u16_u16 {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0cc35 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 19], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_i8_array_string_4683e::call(
            __lhs, __rhs,
        ))
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_3a472 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 23], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_i8_array_string_2acd1::call(
            __lhs, __rhs,
        ))
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_2e46a {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_d0da5(
        __lhs: *const [i8; 4],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __Cr___default_three_way_comparator_i8_array_string_15b43::__Cr_call_i8_array_ref_string_ref_c78a9(
                __lhs, __rhs,
            ),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_19ba8 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_67554(
        __lhs: *const [i8; 5],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __Cr___default_three_way_comparator_i8_array_string_da422::__Cr_call_i8_array_ref_string_ref_e4c2e(
                __lhs, __rhs,
            ),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_b1d17 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 6], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_i8_array_string_07c1f::call(
            __lhs, __rhs,
        ))
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_0ba60 {
    #[inline]
    pub unsafe fn __Cr_call_i8_array_ref_string_ref_58958(
        __lhs: *const [i8; 7],
        __rhs: *const string,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __Cr___default_three_way_comparator_i8_array_string_77144::__Cr_call_i8_array_ref_string_ref_2b1b5(
                __lhs, __rhs,
            ),
        )
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_d6911 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 8], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_i8_array_string_425f7::call(
            __lhs, __rhs,
        ))
    }
}

impl __Cr___lazy_synth_three_way_comparator_less_i8_array_string_27497 {
    #[inline]
    pub unsafe fn call(__lhs: *const [i8; 9], __rhs: *const string) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_i8_array_string_34079::call(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_f32_f32 {
    #[inline]
    pub unsafe fn call(__lhs: f32, __rhs: f32) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_f32_f32::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_i64_i64 {
    #[inline]
    pub unsafe fn call(__lhs: i64, __rhs: i64) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_i64_i64::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_i16_i16 {
    #[inline]
    pub unsafe fn call(__lhs: i16, __rhs: i16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_i16_i16::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_i8_i8 {
    #[inline]
    pub unsafe fn call(__lhs: i8, __rhs: i8) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_i8_i8::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u64_u64 {
    #[inline]
    pub unsafe fn call(__lhs: u64, __rhs: u64) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u64_u64::call(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u16_u16 {
    #[inline]
    pub unsafe fn call(__lhs: u16, __rhs: u16) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_u16_u16::call(__lhs, __rhs))
    }
}
