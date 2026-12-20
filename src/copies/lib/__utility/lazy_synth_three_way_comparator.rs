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
use crate::lib::__utility::default_three_way_comparator::{
    __Cr___default_three_way_comparator_51a15, __Cr___default_three_way_comparator_958c5,
    __default_three_way_comparator_363a, __default_three_way_comparator_7e1f,
    __default_three_way_comparator_const_i8_ptr_string, __default_three_way_comparator_pair_isize_isize_1b46,
    __default_three_way_comparator_pair_usize_usize_c0c0,
};
use crate::lib::__utility::lazy_synth_three_way_comparator::{
    __eager_compare_result, __lazy_compare_result, __lazy_compare_result_0b56, __lazy_compare_result_515e,
    __lazy_compare_result_8fee, __lazy_compare_result_StoreInfoCompare_604e,
    __lazy_compare_result_less_Builtin_Builtin_Builtin, __lazy_compare_result_less_Key_Key_Key,
    __lazy_compare_result_less_OpIndex_OpIndex_OpIndex, __lazy_compare_result_less_e85a,
    __lazy_synth_three_way_comparator_less_3ab3, __lazy_synth_three_way_comparator_less_7024,
    __lazy_synth_three_way_comparator_less_72ce, __lazy_synth_three_way_comparator_less_const_i8_ptr_string,
    __lazy_synth_three_way_comparator_less_e3ed, __lazy_synth_three_way_comparator_less_ef18,
    __lazy_synth_three_way_comparator_less_f28c, __lazy_synth_three_way_comparator_less_f64_f64,
    __lazy_synth_three_way_comparator_less_isize_isize, __lazy_synth_three_way_comparator_less_u8_u8,
};
use crate::lib::__utility::pair::pair;
use crate::lib::string::basic_string;
use crate::lib::tuple::{tuple_SlotKind_i32_const_void_ptr, tuple_ValueNode_ptr_i32};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{
    SourceTextModuleDescriptor_AstModuleRequest, SourceTextModuleDescriptor_AstRawStringComparer,
    SourceTextModuleDescriptor_ModuleRequestComparer,
};
use crate::src::base::address_region::{AddressRegion, AddressRegion_StartAddressLess};
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
    LinearScanAllocator_UnhandledLiveRangeOrdering, LiveRange, TopLevelLiveRange,
};
use crate::src::compiler::backend::register_allocator_verifier::OperandAsKeyLess;
use crate::src::compiler::code_assembler::{CodeAssemblerVariable_Impl, CodeAssemblerVariable_ImplComparator};
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::{HeapObjectRef, MapRef};
use crate::src::compiler::js_inlining_heuristic::{JSInliningHeuristic_Candidate, JSInliningHeuristic_CandidateCompare};
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::loop_finder::LoopFinder_BlockCmp;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_WeakCallbackItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet_Struct;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_ir::PropertyKey;
use crate::src::objects::source_text_module::SourceTextModule;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::parsing::import_attributes::ImportAttributesKeyComparer;
use crate::src::roots::roots::RootIndex;
use crate::src::wasm::wasm_engine::NativeModuleCache_Key;

impl
    __lazy_compare_result<
        LinearScanAllocator_ComputeStateFromManyPredecessors_TopLevelLiveRangeComparator,
        *mut TopLevelLiveRange,
    >
{
    #[inline]
    pub unsafe fn __Cr___less_const_dc9de(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_d5f6e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<OldToNewRememberedSet_Struct, MarkingWorklists_WeakCallbackItem> {
    #[inline]
    pub unsafe fn __Cr___less_const_9686e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_1631a(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Builtin_Builtin_Builtin {
    #[inline]
    pub unsafe fn __Cr___less_const_2e6f0(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Builtin_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_eafd1(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Builtin_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_OpIndex_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn __Cr___less_const_f446f(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_OpIndex_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_168ac(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_OpIndex_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_Key_Key_Key {
    #[inline]
    pub unsafe fn __Cr___less_const_d1ce8(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Key_ref((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_764ad(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Key_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, Builtin> {
    #[inline]
    pub unsafe fn __Cr___less_const_1a33e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Builtin_ref_Builtin_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_d3701(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Builtin_ref_Builtin_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, RootIndex> {
    #[inline]
    pub unsafe fn __Cr___less_const_b0631(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_RootIndex_ref_RootIndex_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_dc465(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_RootIndex_ref_RootIndex_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_less_e85a {
    #[inline]
    pub unsafe fn __Cr___less_const_269d1(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_6e4e(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_13b2e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_6e4e(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, Tagged_Smi> {
    #[inline]
    pub unsafe fn __Cr___less_const_a4ff9(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Tagged_Smi_ref_Tagged_Smi_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_0eb2a(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Tagged_Smi_ref_Tagged_Smi_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, MoveKey> {
    #[inline]
    pub unsafe fn __Cr___less_const_8c657(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_MoveKey_ref_MoveKey_ref((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_f190c(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_MoveKey_ref_MoveKey_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, HeapObjectRef> {
    #[inline]
    pub unsafe fn __Cr___less_const_c6eba(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_d934(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_fc672(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_d934(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, MapRef> {
    #[inline]
    pub unsafe fn __Cr___less_const_90703(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_MapRef_ref_MapRef_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_6819d(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_MapRef_ref_MapRef_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, RpoNumber> {
    #[inline]
    pub unsafe fn __Cr___less_const_b4af4(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_RpoNumber_ref_RpoNumber_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_fd518(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_RpoNumber_ref_RpoNumber_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, Variable> {
    #[inline]
    pub unsafe fn __Cr___less_const_94202(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Variable_ref_Variable_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_77666(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_Variable_ref_Variable_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, OpIndex> {
    #[inline]
    pub unsafe fn __Cr___less_const_df470(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_OpIndex_ref_OpIndex_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_1cc59(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_OpIndex_ref_OpIndex_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, PropertyKey> {
    #[inline]
    pub unsafe fn __Cr___less_const_65dda(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_PropertyKey_ref_PropertyKey_ref(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_37036(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_PropertyKey_ref_PropertyKey_ref(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, NativeModuleCache_Key> {
    #[inline]
    pub unsafe fn __Cr___less_const_6dcad(this: *const Self) -> bool {
        let result = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_f9a5d((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_3e899(this: *const Self) -> bool {
        let result = (*(*this).__comp_)
            .__Cr_call_Key_ref_Key_ref_Key_ref_Key_ref_const_374_f9a5d((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<__Cr_less_8c751, String16> {
    #[inline]
    pub unsafe fn __Cr___less_const_aa49b(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_String16_ref_String16_ref((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_1fd34(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call_String16_ref_String16_ref((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<AddressRegion_StartAddressLess, AddressRegion> {
    #[inline]
    pub unsafe fn __Cr___less_const_cff97(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_2066c(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<ImportAttributesKeyComparer, *const AstRawString> {
    #[inline]
    pub unsafe fn __Cr___less_const_45448(this: *const Self) -> bool {
        let result = ImportAttributesKeyComparer::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_e7692(this: *const Self) -> bool {
        let result = ImportAttributesKeyComparer::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_515e {
    #[inline]
    pub unsafe fn __Cr___less_const_8a74a(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(
            DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(*(*this).__lhs_),
            DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(*(*this).__rhs_),
        );
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_bc0a5(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(
            DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(*(*this).__rhs_),
            DirectHandle::<SourceTextModule>::internal_new_T_674_f08ef(*(*this).__lhs_),
        );
        result
    }
}

impl __lazy_compare_result<SourceTextModuleDescriptor_AstRawStringComparer, *const AstRawString> {
    #[inline]
    pub unsafe fn __Cr___less_const_994d7(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_AstRawStringComparer::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_3468e(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_AstRawStringComparer::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl
    __lazy_compare_result<
        SourceTextModuleDescriptor_ModuleRequestComparer,
        *const SourceTextModuleDescriptor_AstModuleRequest,
    >
{
    #[inline]
    pub unsafe fn __Cr___less_const_91bfc(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_ModuleRequestComparer::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_819cf(this: *const Self) -> bool {
        let result =
            SourceTextModuleDescriptor_ModuleRequestComparer::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<CodeAssemblerVariable_ImplComparator, *mut CodeAssemblerVariable_Impl> {
    #[inline]
    pub unsafe fn __Cr___less_const_25f54(this: *const Self) -> bool {
        let result = CodeAssemblerVariable_ImplComparator::call((*this).__comp_, *(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_9cab1(this: *const Self) -> bool {
        let result = CodeAssemblerVariable_ImplComparator::call((*this).__comp_, *(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_8fee {
    #[inline]
    pub unsafe fn __Cr___less_const_ead62(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_3885b(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<JSInliningHeuristic_CandidateCompare, JSInliningHeuristic_Candidate> {
    #[inline]
    pub unsafe fn __Cr___less_const_85ce4(this: *const Self) -> bool {
        let result = JSInliningHeuristic_CandidateCompare::call((*this).__comp_, (*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_206c6(this: *const Self) -> bool {
        let result = JSInliningHeuristic_CandidateCompare::call((*this).__comp_, (*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<LinearScanAllocator_UnhandledLiveRangeOrdering, *mut LiveRange> {
    #[inline]
    pub unsafe fn __Cr___less_const_01fe7(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_b47c7(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<OperandAsKeyLess, InstructionOperand> {
    #[inline]
    pub unsafe fn __Cr___less_const_430c3(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_dbbc5(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result<LoopFinder_BlockCmp, *const Block> {
    #[inline]
    pub unsafe fn __Cr___less_const_18ee9(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_5dd90(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_StoreInfoCompare_604e {
    #[inline]
    pub unsafe fn __Cr___less_const_ee558(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__lhs_, (*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_42036(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call((*this).__rhs_, (*this).__lhs_);
        result
    }
}

impl __lazy_compare_result_0b56 {
    #[inline]
    pub unsafe fn __Cr___less_const_ff2bd(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__lhs_, *(*this).__rhs_);
        result
    }

    #[inline]
    pub unsafe fn __Cr___greater_const_c222e(this: *const Self) -> bool {
        let result = (*(*this).__comp_).call(*(*this).__rhs_, *(*this).__lhs_);
        result
    }
}

impl __lazy_synth_three_way_comparator_less_const_i8_ptr_string {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_i8_ptr_ref(__lhs: *const i8, __rhs: *const basic_string<i8>) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_const_i8_ptr_string::call_i8_ptr_ref(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_f64_f64 {
    #[inline]
    pub unsafe fn call_f64_ref(__lhs: f64, __rhs: f64) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<f64>::call_f64(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_isize_isize {
    #[inline]
    pub unsafe fn call_isize_ref(__lhs: isize, __rhs: isize) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<isize>::call_isize(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_72ce {
    #[inline]
    pub unsafe fn call_pair_i32_String16_ref(
        __lhs: *const pair<i32, String16>,
        __rhs: *const pair<i32, String16>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_7e1f::call_pair_i32_String16_ref(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_3ab3 {
    #[inline]
    pub unsafe fn call_pair_isize_isize_ref(
        __lhs: pair<isize, isize>,
        __rhs: pair<isize, isize>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_pair_isize_isize_1b46::call_pair_isize_isize_ref(__lhs, __rhs),
        )
    }
}

impl __lazy_synth_three_way_comparator_less_e3ed {
    #[inline]
    pub unsafe fn call_pair_usize_usize_ref(
        __lhs: pair<usize, usize>,
        __rhs: pair<usize, usize>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(
            __default_three_way_comparator_pair_usize_usize_c0c0::call_pair_usize_usize_ref(__lhs, __rhs),
        )
    }
}

impl __lazy_synth_three_way_comparator_less_ef18 {
    #[inline]
    pub unsafe fn call_pair_Node_ptr_usize_ref(
        __lhs: pair<*mut Node, usize>,
        __rhs: pair<*mut Node, usize>,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__default_three_way_comparator_363a::call_pair_Node_ptr_usize_ref(
            __lhs, __rhs,
        ))
    }
}

impl __lazy_synth_three_way_comparator_less_7024 {
    #[inline]
    pub unsafe fn call_tuple_SlotKind_i32_const_void_ptr_ref(
        __lhs: *const tuple_SlotKind_i32_const_void_ptr,
        __rhs: *const tuple_SlotKind_i32_const_void_ptr,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_958c5::<
            tuple_SlotKind_i32_const_void_ptr,
            tuple_SlotKind_i32_const_void_ptr,
        >::call_tuple_SlotKind_i32_const_void_ptr_ref(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_f28c {
    #[inline]
    pub unsafe fn call_tuple_ValueNode_ptr_i32_ref(
        __lhs: *const tuple_ValueNode_ptr_i32,
        __rhs: *const tuple_ValueNode_ptr_i32,
    ) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_958c5::<
            tuple_ValueNode_ptr_i32,
            tuple_ValueNode_ptr_i32,
        >::call_tuple_ValueNode_ptr_i32_ref(__lhs, __rhs))
    }
}

impl __lazy_synth_three_way_comparator_less_u8_u8 {
    #[inline]
    pub unsafe fn call_u8_ref(__lhs: u8, __rhs: u8) -> __eager_compare_result {
        __eager_compare_result::__Cr_new_i32_0cfb6(__Cr___default_three_way_comparator_51a15::<u8>::call_u8(
            __lhs, __rhs,
        ))
    }
}
