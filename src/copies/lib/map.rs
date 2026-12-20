// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{UnwrapIterImplFalse, equal_3};
use crate::lib::functional::less;
use crate::lib::map::{
    LazySynthThreeWayComparatorAssessment, LazySynthThreeWayComparatorI32I32Pair,
    LazySynthThreeWayComparatorJitAllocationUsizeConst, LazySynthThreeWayComparatorRange, MapAssessment,
    MapAstRawString, MapCaseClause, MapCompilationPriority, MapDelayedAssessments, MapDisassemblyCollectorImpl, MapF64,
    MapFieldInfo_2, MapI32I32PairZoneAllocator, MapI32U32, MapI32UnorderedSet, MapJitAllocation, MapLocation,
    MapMeasureUnit, MapNodePtrCodeAssemblerVariableImpl, MapPageMemoryRegion, MapRange, MapScript,
    MapStringBasicStringString, MapU32PairVectorCallTargetVector, MapU32PairVectorU8, MapU32U32,
    MapU32UsizePairAllocator, MapU8, MapUsizeOpIndex, MapUsizeUsize, MapValueCompareAssessment,
    MapValueCompareCodeEntryMapInfo, MapValueCompareI32Usize, MapValueCompareRangeVoid,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueCompareTask,
    MapValueCompareU32VectorConst, MapWasmCodePtr, MultimapCodeEntryMapInfo, MultimapI32,
    MultimapSourceTextModuleDescriptorEntry, MultimapTask, __map_const_iterator, __map_iterator,
    ne_tree_const_iterator,
};
use crate::lib::memory::{
    AllocatorI32ValueTypeTreeNodeScript, UniquePtrI32PairValueTypeTreeNodeF64,
    UniquePtrInstructionOperandValueTypeTreeNodeAssessment, UniquePtrRpoNumberValueTypeTreeNodeDelayedAssessments,
    UniquePtrStringValueTypeTreeNodeStringBasicString, UniquePtrTask, allocator,
};
use crate::lib::string::basic_string;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::{
    TreeAssessment, TreeCodeEntryMapInfo, TreeConstIteratorAstRawStringAstRawString, TreeConstIteratorF64ValueType,
    TreeConstIteratorI32ValueTypeI32, TreeConstIteratorNodePtrValueTypeFieldInfo_2,
    TreeConstIteratorString16ValueTypeDisassemblyCollectorImpl, TreeConstIteratorUsizeValueTypeCodeEntryMapInfo,
    TreeConstIteratorUsizeValueTypeUsize, TreeConstIteratorUsizeValueTypeWasmCodePtr, TreeDelayedAssessments,
    TreeDisassemblyCollectorImpl, TreeF64I32, TreeI32I32PairZoneAllocator, TreeI32Usize, TreeIteratorAssessment,
    TreeIteratorCodeEntryMapInfo, TreeIteratorDelayedAssessments, TreeIteratorDisassemblyCollectorImpl,
    TreeIteratorF64_2, TreeIteratorI32I32ValueType, TreeIteratorI32Usize, TreeIteratorMeasureUnit,
    TreeIteratorNodePtrCodeAssemblerVariableImpl, TreeIteratorPageMemoryRegion, TreeIteratorRange,
    TreeIteratorStringBasicStringConst, TreeIteratorTask, TreeIteratorU8, TreeIteratorUsizeUsize,
    TreeIteratorWasmCodePtr, TreeJitAllocation, TreeMeasureUnit, TreeNodeCaseClause, TreeNodeCodeEntryMapInfo,
    TreeNodeCompilationPriority, TreeNodeI32U32, TreeNodeI32UnorderedSet, TreeNodeI32Usize, TreeNodeJitAllocation,
    TreeNodePtrCodeAssemblerVariableImpl, TreeNodeU32PairVectorU8, TreeNodeU32U32, TreeNodeU32Usize, TreeNodeU8,
    TreeNodeUsizeUsize, TreePageMemoryRegion, TreeRange, TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    TreeStringBasicStringString, TreeTask, TreeU8U8ValueType, TreeUsizeOpIndex, TreeUsizeUsizePairAllocator,
    TreeWasmCodePtr, __tree_node,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_10, forward_as_tuple_2, tuple, tuple_5};
use crate::lib::utility::{
    LazySynthThreeWayComparatorI32Void, LazySynthThreeWayComparatorUsizeVoid, PIECEWISE_CONSTRUCT_STATIC,
    PairI32PairConstF64, PairI32PairValueTypeTreeIteratorMapIterator,
    PairInstructionOperandValueTypeTreeIteratorMapIteratorAssessment, PairRpoNumberValueTypeTreeIteratorMapIterator,
    PairStrValueTypeTreeIteratorMapIterator, PairStringBasicStringConstStringBasicStringConst,
    PairStringValueTypeTreeIteratorMapIteratorString, PairU32VectorConst, PairU8ValueTypeTreeIteratorMapIterator,
    PairUsizeValueTypeTreeIteratorMapIteratorUsizeValueType, PairValueNodePtrValueTypeTreeIteratorMapIteratorRange,
    __default_three_way_comparator, __eager_compare_result, pair, piecewise_construct_t,
};
use crate::opaque::{ValueTypeF64, ValueTypeStringBasicStringConst};
use crate::src::ast::ast::CaseClause;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::base::vector::ConstVector;
use crate::src::common::code_memory_access::{
    JitAllocation, ThreadIsolationStlAllocator, ThreadIsolationStlAllocatorJitAllocation,
};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
use crate::src::compiler::code_assembler::CodeAssemblerVariableImpl;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::common::code_memory_access;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::CharacterClassStringLess;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_allocator::ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2;

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __x: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        __y: pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> bool {
        AstRawStringComparer::call(this as *const AstRawStringComparer, __x.first, __y.first)
    }
}

impl MapValueCompareTask {
    #[inline]
    pub unsafe fn call(self, __x: pair<f64, UniquePtrTask>, __y: pair<f64, UniquePtrTask>) -> bool {
        less::<f64> { _empty: 0, _of: std::marker::PhantomData }.call_f64(__x.first, __y.first)
    }
}

impl MapValueCompareI32Usize {
    #[inline]
    pub unsafe fn call(self, __x: pair<usize, i32>, __y: pair<usize, i32>) -> bool {
        less::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize(__x.first, __y.first)
    }
}

impl MapValueCompareCodeEntryMapInfo {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<usize, CodeEntryMapInfo>,
        __y: *const pair<usize, CodeEntryMapInfo>,
    ) -> bool {
        less::<usize> { _empty: 0, _of: std::marker::PhantomData }.call_usize((*__x).first, (*__y).first)
    }
}

impl MapValueCompareU32VectorConst {
    #[inline]
    pub unsafe fn call_y_u32(self, __x: *const PairU32VectorConst, __y: ConstVector<u32>) -> bool {
        CharacterClassStringLess { _empty: 0 }.call((*__x).first, __y)
    }
}

impl MapValueCompareAssessment {
    #[inline]
    pub unsafe fn call_y_instruction_operand(
        self,
        __x: *const pair<InstructionOperand, *mut Assessment>,
        __y: *const InstructionOperand,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl LazySynthThreeWayComparatorI32I32Pair {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, __lhs: pair<i32, i32>, __rhs: pair<i32, i32>) -> __eager_compare_result {
        LazySynthThreeWayComparatorI32Void::call::<i32, i32, __default_three_way_comparator<i32>>(
            __lhs.first,
            __rhs.first,
        )
    }
}

impl LazySynthThreeWayComparatorJitAllocationUsizeConst {
    #[inline]
    pub unsafe fn call_usize(
        this: *const Self,
        __lhs: *const pair<usize, JitAllocation>,
        __rhs: *const pair<usize, JitAllocation>,
    ) -> __eager_compare_result {
        LazySynthThreeWayComparatorUsizeVoid::call::<usize, usize, __default_three_way_comparator<usize>>(
            (*__lhs).first,
            (*__rhs).first,
        )
    }
}

impl MapMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        TreeMeasureUnit::destroy_measure_unit(&raw mut (*this).__tree);
    }

    pub unsafe fn index_move_measure_unit(this: *mut Self, __k: *const basic_string<i8>) -> *mut MeasureUnit {
        &raw mut (*TreeIteratorMeasureUnit::arrow(
            &TreeMeasureUnit::__emplace_unique_piecewise_construct_t_measure_unit(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*const basic_string<i8>>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

impl MapAstRawString {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator<TreeConstIteratorAstRawStringAstRawString> {
        Self::begin_const(this)
    }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator<TreeConstIteratorAstRawStringAstRawString> {
        Self::end_const(this)
    }
}

impl MapJitAllocation {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> ThreadIsolationStlAllocatorJitAllocation {
        TreeJitAllocation::__alloc::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>(
            &raw const (*this).__tree,
        )
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(code_memory_access::eq(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"map:1358: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        TreeJitAllocation::__node_handle_merge_unique::<TreeNodeJitAllocation, pair<usize, JitAllocation>>(
            &raw mut (*this).__tree,
            &raw mut (*__source).__tree,
        );
    }
}

impl MapPageMemoryRegion {
    #[inline]
    pub unsafe fn emplace_u8_ptr(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> PairStrValueTypeTreeIteratorMapIterator {
        PairStrValueTypeTreeIteratorMapIterator::from_pair_move::<TreeIteratorPageMemoryRegion>(
            TreePageMemoryRegion::__emplace_unique_u8_ptr(&raw mut (*this).__tree, __args, __args_2),
        )
    }
}

impl MapU8 {
    #[inline]
    pub unsafe fn emplace_u8_ref(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut i32,
    ) -> PairU8ValueTypeTreeIteratorMapIterator {
        PairU8ValueTypeTreeIteratorMapIterator::from_pair_move::<TreeIteratorU8>(
            TreeU8U8ValueType::__emplace_unique_u8_ref(&raw mut (*this).__tree, __args, __args_2),
        )
    }
}

impl MapWasmCodePtr {
    #[inline]
    pub unsafe fn emplace_hint_wasm_code(
        this: *mut Self,
        __p: __map_const_iterator<TreeConstIteratorUsizeValueTypeWasmCodePtr>,
        __args: *mut usize,
        __args_3: *mut *mut WasmCode,
    ) -> __map_iterator<TreeIteratorWasmCodePtr> {
        __map_iterator::<TreeIteratorWasmCodePtr>::from___value_type(
            TreeWasmCodePtr::__emplace_hint_unique_usize___value_type(
                &raw mut (*this).__tree,
                __p.__i,
                __args,
                __args_3,
            )
            .first,
        )
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        __p: *mut PairStringBasicStringConstStringBasicStringConst,
    ) -> PairStringValueTypeTreeIteratorMapIteratorString {
        PairStringValueTypeTreeIteratorMapIteratorString::from_pair_move::<TreeIteratorStringBasicStringConst>(
            TreeStringBasicStringString::__emplace_unique::<
                *mut PairStringBasicStringConstStringBasicStringConst,
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                PairStringBasicStringConstStringBasicStringConst,
                basic_string<i8>,
                (),
                (),
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >(&raw mut (*this).__tree, __p),
        )
    }

    #[inline]
    pub unsafe fn find_string_basic_string(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> __map_iterator<TreeIteratorStringBasicStringConst> {
        __map_iterator::<TreeIteratorStringBasicStringConst>::from___value_type(TreeStringBasicStringString::find::<
            basic_string<i8>,
            __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            (),
            (),
        >(&raw mut (*this).__tree, __k))
    }
}

impl MapAssessment {
    #[inline]
    pub unsafe fn insert_instruction_operand(
        this: *mut Self,
        __v: *const pair<InstructionOperand, *mut Assessment>,
    ) -> PairInstructionOperandValueTypeTreeIteratorMapIteratorAssessment {
        PairInstructionOperandValueTypeTreeIteratorMapIteratorAssessment::from_pair_move::<TreeIteratorAssessment>(
            TreeAssessment::__emplace_unique_instruction_operand_value_type(&raw mut (*this).__tree, __v),
        )
    }

    pub unsafe fn index_instruction_operand(this: *mut Self, __k: *const InstructionOperand) -> *mut *mut Assessment {
        &raw mut (*TreeIteratorAssessment::arrow(
            &TreeAssessment::__emplace_unique_tuple::<
                *const InstructionOperand,
                tuple_5,
                LazySynthThreeWayComparatorAssessment,
                (),
                UniquePtrInstructionOperandValueTypeTreeNodeAssessment,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const InstructionOperand>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

impl MapDelayedAssessments {
    #[inline]
    pub unsafe fn try_emplace_rpo_number(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> PairRpoNumberValueTypeTreeIteratorMapIterator {
        PairRpoNumberValueTypeTreeIteratorMapIterator::from_pair_move::<TreeIteratorDelayedAssessments>(
            TreeDelayedAssessments::__emplace_unique_tuple::<
                *const RpoNumber,
                tuple_5,
                (),
                (),
                UniquePtrRpoNumberValueTypeTreeNodeDelayedAssessments,
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const RpoNumber>(__k),
                &mut forward_as_tuple_2(),
            ),
        )
    }
}

impl MapF64 {
    #[inline]
    pub unsafe fn try_emplace_move(
        this: *mut Self,
        __k: *mut pair<i32, String16>,
        __args: *mut f64,
    ) -> PairI32PairValueTypeTreeIteratorMapIterator {
        PairI32PairValueTypeTreeIteratorMapIterator::from_pair_move::<TreeIteratorF64_2>(
            TreeF64I32::__emplace_unique_piecewise_construct_t_tuple_3::<
                *const piecewise_construct_t,
                *mut pair<i32, String16>,
                *mut tuple<*mut f64>,
                __tree_node<ValueTypeF64, PairI32PairConstF64>,
                tuple<*mut f64>,
                UniquePtrI32PairValueTypeTreeNodeF64,
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple::<*mut pair<i32, String16>>(__k),
                &mut forward_as_tuple::<*mut f64>(__args),
            ),
        )
    }
}

impl MapRange {
    #[inline]
    pub unsafe fn insert_or_assign(
        this: *mut Self,
        __k: *const *mut ValueNode,
        __v: *mut Range,
    ) -> PairValueNodePtrValueTypeTreeIteratorMapIteratorRange {
        let mut result = TreeRange::__emplace_unique_2::<
            *const *mut ValueNode,
            *mut Range,
            *const *mut ValueNode,
            *mut Range,
            MapValueCompareRangeVoid,
            LazySynthThreeWayComparatorRange,
        >(&raw mut (*this).__tree, __k, __v);
        let parts = &raw mut result;
        let __iter = &raw mut (*parts).first;
        let __inserted = &raw mut (*parts).second;
        if !*__inserted {
            (*TreeIteratorRange::arrow(__iter)).second = *__v;
        }
        PairValueNodePtrValueTypeTreeIteratorMapIteratorRange::from_pair_move::<TreeIteratorRange>(result)
    }
}

impl MapUsizeUsize {
    #[inline]
    pub unsafe fn erase(
        this: *mut Self,
        __p: __map_const_iterator<TreeConstIteratorUsizeValueTypeUsize>,
    ) -> __map_iterator<TreeIteratorUsizeUsize> {
        __map_iterator::<TreeIteratorUsizeUsize>::from___value_type(TreeUsizeUsizePairAllocator::erase::<
            TreeNodeUsizeUsize,
            allocator<TreeNodeUsizeUsize>,
        >(&raw mut (*this).__tree, __p.__i))
    }

    #[inline]
    pub unsafe fn lower_bound_usize(
        this: *const Self,
        __k: *const usize,
    ) -> __map_const_iterator<TreeConstIteratorUsizeValueTypeUsize> {
        __map_const_iterator::<TreeConstIteratorUsizeValueTypeUsize>::from___value_type(
            TreeUsizeUsizePairAllocator::__lower_bound_unique_usize(&raw const (*this).__tree, __k),
        )
    }
}

impl MapDisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn erase_tree_iterator_string16(
        this: *mut Self,
        __p: __map_iterator<TreeIteratorDisassemblyCollectorImpl>,
    ) -> __map_iterator<TreeIteratorDisassemblyCollectorImpl> {
        __map_iterator::<TreeIteratorDisassemblyCollectorImpl>::from___value_type(
            TreeDisassemblyCollectorImpl::erase_string16(
                &raw mut (*this).__tree,
                TreeConstIteratorString16ValueTypeDisassemblyCollectorImpl::from___tree_iterator(__p.__i),
            ),
        )
    }
}

impl MapUsizeOpIndex {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const OpIndex) -> usize {
        TreeUsizeOpIndex::__count_unique(&raw const (*this).__tree, __k)
    }
}

impl MapCaseClause {
    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const i32) -> bool {
        ne_tree_const_iterator::<i32, *mut CaseClause, TreeNodeCaseClause>(
            Self::find_const(this, __k),
            Self::end_const(this),
        )
    }
}

impl MapI32I32PairZoneAllocator {
    #[inline]
    pub unsafe fn lower_bound(this: *mut Self, __k: *const i32) -> __map_iterator<TreeIteratorI32I32ValueType> {
        __map_iterator::<TreeIteratorI32I32ValueType>::from___value_type(
            TreeI32I32PairZoneAllocator::__lower_bound_unique(&raw mut (*this).__tree, __k),
        )
    }

    #[inline]
    pub unsafe fn lower_bound_const(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<TreeConstIteratorI32ValueTypeI32> {
        __map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::from___value_type(
            TreeI32I32PairZoneAllocator::__lower_bound_unique_const(&raw const (*this).__tree, __k),
        )
    }

    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const i32) -> __map_iterator<TreeIteratorI32I32ValueType> {
        __map_iterator::<TreeIteratorI32I32ValueType>::from___value_type(
            TreeI32I32PairZoneAllocator::__upper_bound_unique(&raw mut (*this).__tree, __k),
        )
    }

    #[inline]
    pub unsafe fn upper_bound_const(
        this: *const Self,
        __k: *const i32,
    ) -> __map_const_iterator<TreeConstIteratorI32ValueTypeI32> {
        __map_const_iterator::<TreeConstIteratorI32ValueTypeI32>::from___value_type(
            TreeI32I32PairZoneAllocator::__upper_bound_unique_const(&raw const (*this).__tree, __k),
        )
    }
}

impl rt::Destroy for MapMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapMeasureUnit) { MapMeasureUnit::destroy_measure_unit(this) }
}

impl rt::Destroy for MapI32UnorderedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32UnorderedSet) {
        MapI32UnorderedSet::destroy::<TreeNodeI32UnorderedSet, ()>(this)
    }
}

impl rt::Destroy for MapScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapScript) { MapScript::destroy_4::<AllocatorI32ValueTypeTreeNodeScript>(this) }
}

impl rt::Destroy for MapU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU8) { MapU8::destroy::<TreeNodeU8, ()>(this) }
}

impl rt::Destroy for MapI32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32U32) { MapI32U32::destroy::<TreeNodeI32U32, ()>(this) }
}

impl rt::Destroy for MapU32PairVectorU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairVectorU8) {
        MapU32PairVectorU8::destroy::<TreeNodeU32PairVectorU8, ()>(this)
    }
}

impl rt::Destroy for MapU32PairVectorCallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairVectorCallTargetVector) { MapU32PairVectorCallTargetVector::destroy_5(this) }
}

impl rt::Destroy for MapU32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32U32) { MapU32U32::destroy::<TreeNodeU32U32, ()>(this) }
}

impl rt::Destroy for MapCompilationPriority {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCompilationPriority) {
        MapCompilationPriority::destroy::<TreeNodeCompilationPriority, ()>(this)
    }
}

impl rt::Destroy for MapU32UsizePairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32UsizePairAllocator) {
        MapU32UsizePairAllocator::destroy_4::<allocator<TreeNodeU32Usize>>(this)
    }
}

impl rt::Destroy for MapJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJitAllocation) {
        MapJitAllocation::destroy_4::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(this)
    }
}

impl rt::Destroy for MapLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocation) { MapLocation::destroy_3(this) }
}

impl MapNodePtrCodeAssemblerVariableImpl {
    pub unsafe fn index_code_assembler_variable_impl(
        this: *mut Self,
        __k: *const *mut CodeAssemblerVariableImpl,
    ) -> *mut *mut Node {
        &raw mut (*TreeIteratorNodePtrCodeAssemblerVariableImpl::arrow(
            &TreeNodePtrCodeAssemblerVariableImpl::__emplace_unique_piecewise_construct_t_node(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_10::<*const *mut CodeAssemblerVariableImpl>(__k),
                &mut forward_as_tuple_2(),
            )
            .first,
        ))
        .second
    }
}

#[inline]
pub unsafe fn eq(__x: *const MapFieldInfo_2, __y: *const MapFieldInfo_2) -> bool {
    MapFieldInfo_2::size(__x) == MapFieldInfo_2::size(__y)
        && equal_3::<
            __map_const_iterator<TreeConstIteratorNodePtrValueTypeFieldInfo_2>,
            __map_const_iterator<TreeConstIteratorNodePtrValueTypeFieldInfo_2>,
            UnwrapIterImplFalse<__map_const_iterator<TreeConstIteratorNodePtrValueTypeFieldInfo_2>>,
        >(MapFieldInfo_2::begin_const(__x), MapFieldInfo_2::end_const(__x), MapFieldInfo_2::begin_const(__y))
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn construct_with_comp(
        this: *mut Self,
        __comp: AstRawStringComparer,
        __a: ZoneAllocatorAstRawStringPtrPairSourceTextModuleDescriptorEntry_2,
    ) {
        TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::construct_with_a(
            &raw mut (*this).__tree,
            MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::from_c(__comp),
            __a,
        );
    }
}

impl MultimapI32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __p: pair<usize, i32>) -> __map_iterator<TreeIteratorI32Usize> {
        __map_iterator::<TreeIteratorI32Usize>::from___value_type(TreeI32Usize::__emplace_multi::<
            pair<usize, i32>,
            pair<usize, i32>,
        >(&raw mut (*this).__tree, __p))
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> __map_iterator<TreeIteratorI32Usize> {
        __map_iterator::<TreeIteratorI32Usize>::from___value_type(
            TreeI32Usize::find::<usize, TreeNodeI32Usize, (), ()>(&raw mut (*this).__tree, __k),
        )
    }
}

impl MultimapTask {
    #[inline]
    pub unsafe fn erase_f64(
        this: *mut Self,
        __p: __map_iterator<TreeIteratorTask>,
    ) -> __map_iterator<TreeIteratorTask> {
        __map_iterator::<TreeIteratorTask>::from___value_type(TreeTask::erase_tree_const_iterator(
            &raw mut (*this).__tree,
            TreeConstIteratorF64ValueType::from___tree_iterator(__p.__i),
        ))
    }
}

impl MultimapCodeEntryMapInfo {
    #[inline]
    pub unsafe fn erase_usize(
        this: *mut Self,
        __f: __map_const_iterator<TreeConstIteratorUsizeValueTypeCodeEntryMapInfo>,
        __l: __map_const_iterator<TreeConstIteratorUsizeValueTypeCodeEntryMapInfo>,
    ) -> __map_iterator<TreeIteratorCodeEntryMapInfo> {
        __map_iterator::<TreeIteratorCodeEntryMapInfo>::from___value_type(TreeCodeEntryMapInfo::erase_with_l::<
            pair<usize, CodeEntryMapInfo>,
            allocator<TreeNodeCodeEntryMapInfo>,
        >(
            &raw mut (*this).__tree, __f.__i, __l.__i
        ))
    }

    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> __map_iterator<TreeIteratorCodeEntryMapInfo> {
        __map_iterator::<TreeIteratorCodeEntryMapInfo>::from___value_type(TreeCodeEntryMapInfo::__upper_bound_multi(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn equal_range(
        this: *mut Self,
        __k: *const usize,
    ) -> PairUsizeValueTypeTreeIteratorMapIteratorUsizeValueType {
        PairUsizeValueTypeTreeIteratorMapIteratorUsizeValueType::from_pair_move_5::<TreeIteratorCodeEntryMapInfo>(
            TreeCodeEntryMapInfo::__equal_range_multi(&raw mut (*this).__tree, __k),
        )
    }
}
