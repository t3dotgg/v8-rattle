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
use crate::lib::algorithm::{UnwrapIterImplFalse, equal_2};
use crate::lib::functional::LessVoid;
use crate::lib::iterator::reverse_iterator;
use crate::lib::map::{
    CompilationPriorities, LazySynthThreeWayComparatorAssessment, LazySynthThreeWayComparatorBreakpointInfo,
    LazySynthThreeWayComparatorDisassemblyCollectorImpl, LazySynthThreeWayComparatorMapRefZoneCompactSet,
    LazySynthThreeWayComparatorRange, MapAstRawString, MapBreakpointInfo, MapCalendar, MapCaseClause,
    MapConstIteratorCaseClause, MapConstIteratorCodeEntryMapInfo, MapConstIteratorFieldInfo_2, MapConstIteratorI32I32,
    MapConstIteratorUsizeUsize, MapConstIteratorWasmCodePtr, MapDateTimePatternGenerator, MapDelayedAssessments,
    MapDisassemblyCollectorImpl, MapF64, MapFieldInfo_2, MapI32I32ZoneAllocator, MapI32U32, MapI32UnorderedSet,
    MapIteratorAssessment, MapIteratorCodeEntryMapInfo, MapIteratorDelayedAssessments,
    MapIteratorDisassemblyCollectorImpl, MapIteratorI32I32, MapIteratorI32Usize, MapIteratorJitAllocation,
    MapIteratorOpIndex, MapIteratorPageMemoryRegion, MapIteratorRange, MapIteratorStringConst, MapIteratorTask,
    MapIteratorUsizeUsize, MapIteratorWasmCodePtr, MapJitAllocation, MapLocation, MapMapRefZoneCompactSet,
    MapMeasureUnit, MapNodeCodeAssemblerVariableImpl, MapOpIndex, MapPageMemoryRegion, MapPairZoneAllocator, MapRange,
    MapScript, MapSimpleDateFormat, MapStringBasicStringString, MapU32PairCallTargetVector, MapU32PairU8, MapU32U32,
    MapU32UsizeAllocator, MapU8, MapUsizeOpIndex, MapUsizeUsize, MapValueCompareAssessment,
    MapValueCompareBreakpointInfoVoid, MapValueCompareMapRefZoneCompactSetVoid, MapValueCompareRangeVoid,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2, MapValueCompareU32Vector, MapWasmCodePtr,
    MultimapCodeEntryMapInfo, MultimapI32, MultimapSourceTextModuleDescriptorEntry, MultimapTask, __map_const_iterator,
    __map_iterator, __map_value_compare, ne_tree_const_iterator,
};
use crate::lib::memory::{
    UniquePtrString16ValueTypeDisassemblyCollectorImpl, allocator, default_delete, unique_ptr, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::{
    TreeAssessment, TreeBreakpointInfo, TreeCalendar, TreeCodeEntryMapInfo, TreeConstIteratorAstRawString,
    TreeDateTimePatternGenerator, TreeDelayedAssessments, TreeDisassemblyCollectorImpl, TreeF64I32,
    TreeI32I32ZoneAllocator, TreeI32Usize, TreeIteratorF64, TreeIteratorMapRefZoneCompactSet, TreeJitAllocation,
    TreeMapRefZoneCompactSet, TreeMeasureUnit, TreeNodeAssessment, TreeNodeBreakpointInfo,
    TreeNodeCodeAssemblerVariableImpl, TreeNodeCodeEntryMapInfo, TreeNodeCompilationPriority, TreeNodeF64,
    TreeNodeI32U32, TreeNodeI32UnorderedSet, TreeNodeI32Usize, TreeNodeJitAllocation, TreeNodeOpIndex, TreeNodeScript,
    TreeNodeStringConst, TreeNodeU32PairU8, TreeNodeU32U32, TreeNodeU32UsizeValueType, TreeNodeU8, TreeNodeUsizeUsize,
    TreeOpIndexPair, TreePageMemoryRegion, TreeRange, TreeSimpleDateFormat,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringString, TreeTask, TreeUsizeOpIndex,
    TreeUsizeUsizeValueType, TreeWasmCodePtr, __tree_const_iterator, __tree_iterator, __tree_node_destructor,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairString16ConstDisassemblyCollectorImpl, pair};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::base::vector::ConstVector;
use crate::src::common::code_memory_access;
use crate::src::common::code_memory_access::{JitAllocation, StlAllocator};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
use crate::src::compiler::code_assembler::CodeAssemblerVariableImpl;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_debugger_agent_impl::{BreakpointInfo, DisassemblyCollectorImpl};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_range::Range;
use crate::src::regexp::regexp_ast::{CharacterClassStringLess, Tree};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_compact_set::ZoneCompactSet;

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

impl MapValueCompareU32Vector {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<ConstVector<u32>, *mut Tree>,
        __y: *const pair<ConstVector<u32>, *mut Tree>,
    ) -> bool {
        CharacterClassStringLess { _empty: 0 }.call((*__x).first, (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: *const pair<ConstVector<u32>, *mut Tree>, __y: ConstVector<u32>) -> bool {
        CharacterClassStringLess { _empty: 0 }.call((*__x).first, __y)
    }
}

impl MapValueCompareAssessment {
    #[inline]
    pub unsafe fn call(
        self,
        __x: *const pair<InstructionOperand, *mut Assessment>,
        __y: *const pair<InstructionOperand, *mut Assessment>,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(&raw const (*__x).first, &raw const (*__y).first)
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: *const pair<InstructionOperand, *mut Assessment>,
        __y: *const InstructionOperand,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(&raw const (*__x).first, __y)
    }
}

impl MapMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        TreeMeasureUnit::destroy_measure_unit(&raw mut (*this).__tree);
    }

    pub unsafe fn index_measure_unit(this: *mut Self, __k: *const string) -> *mut MeasureUnit {
        &raw mut (*__tree_iterator::arrow(
            &TreeMeasureUnit::__emplace_unique_string_move(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_2::<string, _, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapCalendar {
    #[inline]
    pub unsafe fn destroy_calendar(this: *mut Self) { TreeCalendar::destroy_calendar(&raw mut (*this).__tree); }
}

impl MapDateTimePatternGenerator {
    #[inline]
    pub unsafe fn destroy_date_time_pattern_generator(this: *mut Self) {
        TreeDateTimePatternGenerator::destroy_date_time_pattern_generator(&raw mut (*this).__tree);
    }
}

impl MapSimpleDateFormat {
    #[inline]
    pub unsafe fn destroy_simple_date_format(this: *mut Self) {
        TreeSimpleDateFormat::destroy_simple_date_format(&raw mut (*this).__tree);
    }
}

impl MapCaseClause {
    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator<MapConstIteratorCaseClause> {
        reverse_iterator::new(Self::end(this))
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, __k: *const i32) -> bool {
        ne_tree_const_iterator(Self::find(this, __k), Self::end(this))
    }
}

impl MapAstRawString {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __map_const_iterator<TreeConstIteratorAstRawString> { Self::begin(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __map_const_iterator<TreeConstIteratorAstRawString> { Self::end(this) }
}

impl MapJitAllocation {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> StlAllocator<pair<usize, JitAllocation>> {
        TreeJitAllocation::__alloc::<StlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>(
            &raw const (*this).__tree,
        )
    }

    #[inline]
    pub unsafe fn insert_first(this: *mut Self, __first: MapIteratorJitAllocation, __last: MapIteratorJitAllocation) {
        TreeJitAllocation::__insert_range_unique(&raw mut (*this).__tree, __first, __last);
    }

    #[inline]
    pub unsafe fn merge(this: *mut Self, __source: *mut Self) {
        rt::check!(code_memory_access::eq(Self::get_allocator(__source), Self::get_allocator(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"map:1358: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr()));
        TreeJitAllocation::__node_handle_merge_unique::<TreeNodeJitAllocation, _>(
            &raw mut (*this).__tree,
            &raw mut (*__source).__tree,
        );
    }
}

impl MapPageMemoryRegion {
    #[inline]
    pub unsafe fn emplace_u8(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> pair<MapIteratorPageMemoryRegion, bool> {
        pair::<MapIteratorPageMemoryRegion, bool>::from_pair(TreePageMemoryRegion::__emplace_unique_page_memory_region(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}

impl MapWasmCodePtr {
    #[inline]
    pub unsafe fn emplace_hint_wasm_code(
        this: *mut Self,
        __p: MapConstIteratorWasmCodePtr,
        __args: *mut usize,
        __args_2: *mut *mut WasmCode,
    ) -> MapIteratorWasmCodePtr {
        MapIteratorWasmCodePtr::from___value_type(
            TreeWasmCodePtr::__emplace_hint_unique_usize(&raw mut (*this).__tree, __p.__i, __args, __args_2).first,
        )
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn insert_pair_string_basic_string(
        this: *mut Self,
        __p: *mut pair<string, string>,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair(
            TreeStringBasicStringString::__emplace_unique_string_value_type(&raw mut (*this).__tree, __p),
        )
    }

    #[inline]
    pub unsafe fn find_mut_string_basic_string(this: *mut Self, __k: *const string) -> MapIteratorStringConst {
        MapIteratorStringConst::from___value_type(
            TreeStringBasicStringString::find_mut::<_, TreeNodeStringConst, (), ()>(&raw mut (*this).__tree, __k),
        )
    }
}

impl MapMapRefZoneCompactSet {
    #[inline]
    pub unsafe fn insert_node(
        this: *mut Self,
        __p: *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
    ) -> pair<__map_iterator<TreeIteratorMapRefZoneCompactSet>, bool> {
        pair::<__map_iterator<TreeIteratorMapRefZoneCompactSet>, bool>::from_pair(
            TreeMapRefZoneCompactSet::__emplace_unique_5::<
                *mut pair<*mut Node, ZoneCompactSet<MapRef>>,
                *mut Node,
                MapValueCompareMapRefZoneCompactSetVoid,
                LazySynthThreeWayComparatorMapRefZoneCompactSet,
                (),
                (),
            >(&raw mut (*this).__tree, __p),
        )
    }
}

impl MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment> {
    #[inline]
    pub unsafe fn insert_instruction_operand_2(
        this: *mut Self,
        __v: *const pair<InstructionOperand, *mut Assessment>,
    ) -> pair<MapIteratorAssessment, bool> {
        pair::<MapIteratorAssessment, bool>::from_pair(TreeAssessment::__emplace_unique_6::<
            _,
            TreeNodeAssessment,
            InstructionOperand,
            LazySynthThreeWayComparatorAssessment,
            (),
            (),
        >(&raw mut (*this).__tree, __v))
    }

    pub unsafe fn index_copy(this: *mut Self, __k: *const InstructionOperand) -> *mut *mut Assessment {
        &raw mut (*__tree_iterator::arrow(
            &TreeAssessment::__emplace_unique_piecewise_construct_t::<_, _, LazySynthThreeWayComparatorAssessment, ()>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const InstructionOperand>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapOpIndex {
    #[inline]
    pub unsafe fn insert_copy(this: *mut Self, __v: *const pair<OpIndex, OpIndex>) -> pair<MapIteratorOpIndex, bool> {
        pair::<MapIteratorOpIndex, bool>::from_pair(
            TreeOpIndexPair::__emplace_unique_5::<TreeNodeOpIndex, OpIndex, ()>(&raw mut (*this).__tree, __v),
        )
    }
}

impl MapDelayedAssessments {
    #[inline]
    pub unsafe fn try_emplace_rpo_number(
        this: *mut Self,
        __k: *const RpoNumber,
    ) -> pair<MapIteratorDelayedAssessments, bool> {
        pair::<MapIteratorDelayedAssessments, bool>::from_pair(
            TreeDelayedAssessments::__emplace_unique_piecewise_construct_t::<_, _, (), ()>(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const RpoNumber>>(__k),
                &mut forward_as_tuple(),
            ),
        )
    }
}

impl MapF64 {
    #[inline]
    pub unsafe fn try_emplace(
        this: *mut Self,
        __k: *mut pair<i32, String16>,
        __args: *mut f64,
    ) -> pair<__map_iterator<TreeIteratorF64>, bool> {
        pair::<__map_iterator<TreeIteratorF64>, bool>::from_pair(TreeF64I32::__emplace_unique_tuple::<
            _,
            _,
            (),
            (),
            unique_ptr_2<TreeNodeF64, __tree_node_destructor<allocator<TreeNodeF64>>>,
            (),
            (),
        >(
            &raw mut (*this).__tree,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_2::<pair<i32, String16>, _, tuple_1_2<*mut pair<i32, String16>>>(__k),
            &mut forward_as_tuple_2::<f64, _, tuple_1_2<*mut f64>>(__args),
        ))
    }
}

impl MapRange {
    #[inline]
    pub unsafe fn insert_or_assign(
        this: *mut Self,
        __k: *const *mut ValueNode,
        __v: *mut Range,
    ) -> pair<MapIteratorRange, bool> {
        let mut result = TreeRange::__emplace_unique_2::<
            *const *mut ValueNode,
            *mut Range,
            _,
            _,
            MapValueCompareRangeVoid,
            LazySynthThreeWayComparatorRange,
        >(&raw mut (*this).__tree, __k, __v);
        let parts = &raw mut result;
        let __iter = &raw mut (*parts).first;
        let __inserted = &raw mut (*parts).second;
        if !*__inserted {
            (*__tree_iterator::arrow(__iter)).second = *__v;
        }
        pair::<MapIteratorRange, bool>::from_pair(result)
    }
}

impl MapUsizeUsize {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: MapConstIteratorUsizeUsize) -> MapIteratorUsizeUsize {
        MapIteratorUsizeUsize::from___value_type(TreeUsizeUsizeValueType::erase::<_, allocator<TreeNodeUsizeUsize>>(
            &raw mut (*this).__tree,
            __p.__i,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound_usize(this: *const Self, __k: *const usize) -> MapConstIteratorUsizeUsize {
        MapConstIteratorUsizeUsize::from___value_type(TreeUsizeUsizeValueType::__lower_bound_unique_usize(
            &raw const (*this).__tree,
            __k,
        ))
    }
}

impl MapDisassemblyCollectorImpl {
    #[inline]
    pub unsafe fn erase_tree_iterator_string16(
        this: *mut Self,
        __p: MapIteratorDisassemblyCollectorImpl,
    ) -> MapIteratorDisassemblyCollectorImpl {
        MapIteratorDisassemblyCollectorImpl::from___value_type(TreeDisassemblyCollectorImpl::erase_string16(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }

    pub unsafe fn index_copy_string16(
        this: *mut Self,
        __k: *const String16,
    ) -> *mut unique_ptr<DisassemblyCollectorImpl, default_delete<DisassemblyCollectorImpl>> {
        &raw mut (*__tree_iterator::arrow(
            &TreeDisassemblyCollectorImpl::__emplace_unique_tuple::<
                _,
                _,
                __map_value_compare<String16, PairString16ConstDisassemblyCollectorImpl, LessVoid>,
                LazySynthThreeWayComparatorDisassemblyCollectorImpl,
                UniquePtrString16ValueTypeDisassemblyCollectorImpl,
                *const String16,
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const String16>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapUsizeOpIndex {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const OpIndex) -> usize {
        TreeUsizeOpIndex::__count_unique(&raw const (*this).__tree, __k)
    }
}

impl MapI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn lower_bound_mut(this: *mut Self, __k: *const i32) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__lower_bound_unique_mut(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn lower_bound(this: *const Self, __k: *const i32) -> MapConstIteratorI32I32 {
        MapConstIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__lower_bound_unique(
            &raw const (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound_mut(this: *mut Self, __k: *const i32) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__upper_bound_unique_mut(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn upper_bound(this: *const Self, __k: *const i32) -> MapConstIteratorI32I32 {
        MapConstIteratorI32I32::from___value_type(TreeI32I32ZoneAllocator::__upper_bound_unique(
            &raw const (*this).__tree,
            __k,
        ))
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
    unsafe fn destroy(this: *mut MapScript) { MapScript::destroy_2::<allocator<TreeNodeScript>>(this) }
}

impl rt::Destroy for MapU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU8) { MapU8::destroy::<TreeNodeU8, ()>(this) }
}

impl rt::Destroy for MapI32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32U32) { MapI32U32::destroy::<TreeNodeI32U32, ()>(this) }
}

impl rt::Destroy for MapU32PairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairU8) { MapU32PairU8::destroy::<TreeNodeU32PairU8, ()>(this) }
}

impl rt::Destroy for MapU32PairCallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairCallTargetVector) { MapU32PairCallTargetVector::destroy_8(this) }
}

impl rt::Destroy for MapU32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32U32) { MapU32U32::destroy::<TreeNodeU32U32, ()>(this) }
}

impl rt::Destroy for CompilationPriorities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationPriorities) {
        CompilationPriorities::destroy::<TreeNodeCompilationPriority, ()>(this)
    }
}

impl rt::Destroy for MapU32UsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32UsizeAllocator) {
        MapU32UsizeAllocator::destroy_2::<allocator<TreeNodeU32UsizeValueType>>(this)
    }
}

impl rt::Destroy for MapJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJitAllocation) {
        MapJitAllocation::destroy_2::<StlAllocator<TreeNodeJitAllocation>>(this)
    }
}

impl rt::Destroy for MapLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocation) { MapLocation::destroy_5(this) }
}

impl MapNodeCodeAssemblerVariableImpl {
    pub unsafe fn index_copy_code_assembler_variable_impl(
        this: *mut Self,
        __k: *const *mut CodeAssemblerVariableImpl,
    ) -> *mut *mut Node {
        &raw mut (*__tree_iterator::arrow(
            &TreeNodeCodeAssemblerVariableImpl::__emplace_unique_code_assembler_variable_impl(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const *mut CodeAssemblerVariableImpl>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapBreakpointInfo {
    pub unsafe fn index_copy_string16(this: *mut Self, __k: *const String16) -> *mut BreakpointInfo {
        &raw mut (*__tree_iterator::arrow(
            &TreeBreakpointInfo::__emplace_unique_tuple::<
                _,
                _,
                MapValueCompareBreakpointInfoVoid,
                LazySynthThreeWayComparatorBreakpointInfo,
                unique_ptr_2<TreeNodeBreakpointInfo, __tree_node_destructor<allocator<TreeNodeBreakpointInfo>>>,
                (),
                (),
            >(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_with_arg::<_, tuple_1<*const String16>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

#[inline]
pub unsafe fn eq(__x: *const MapFieldInfo_2, __y: *const MapFieldInfo_2) -> bool {
    MapFieldInfo_2::size(__x) == MapFieldInfo_2::size(__y)
        && equal_2::<_, MapConstIteratorFieldInfo_2, UnwrapIterImplFalse<MapConstIteratorFieldInfo_2>>(
            MapFieldInfo_2::begin(__x),
            MapFieldInfo_2::end(__x),
            MapFieldInfo_2::begin(__y),
        )
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn construct_with_comp(
        this: *mut Self,
        __comp: AstRawStringComparer,
        __a: ZoneAllocator<pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>>,
    ) {
        TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2::construct_with_value(
            &raw mut (*this).__tree,
            MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::from_value(__comp),
            __a,
        );
    }
}

impl MultimapI32 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __p: pair<usize, i32>) -> MapIteratorI32Usize {
        MapIteratorI32Usize::from___value_type(TreeI32Usize::__emplace_multi::<pair<usize, i32>, _>(
            &raw mut (*this).__tree,
            __p,
        ))
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const usize) -> MapIteratorI32Usize {
        MapIteratorI32Usize::from___value_type(TreeI32Usize::find_mut::<_, TreeNodeI32Usize, (), ()>(
            &raw mut (*this).__tree,
            __k,
        ))
    }
}

impl MultimapTask {
    #[inline]
    pub unsafe fn erase_f64(this: *mut Self, __p: MapIteratorTask) -> MapIteratorTask {
        MapIteratorTask::from___value_type(TreeTask::erase_tree_const_iterator(
            &raw mut (*this).__tree,
            __tree_const_iterator::from___tree_iterator(__p.__i),
        ))
    }
}

impl MultimapCodeEntryMapInfo {
    #[inline]
    pub unsafe fn erase_usize(
        this: *mut Self,
        __f: MapConstIteratorCodeEntryMapInfo,
        __l: MapConstIteratorCodeEntryMapInfo,
    ) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(TreeCodeEntryMapInfo::erase_with___tree_const_iterator::<
            _,
            allocator<TreeNodeCodeEntryMapInfo>,
        >(&raw mut (*this).__tree, __f.__i, __l.__i))
    }

    #[inline]
    pub unsafe fn upper_bound(this: *mut Self, __k: *const usize) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(TreeCodeEntryMapInfo::__upper_bound_multi(
            &raw mut (*this).__tree,
            __k,
        ))
    }

    #[inline]
    pub unsafe fn equal_range(
        this: *mut Self,
        __k: *const usize,
    ) -> pair<MapIteratorCodeEntryMapInfo, MapIteratorCodeEntryMapInfo> {
        pair::from_pair_4(TreeCodeEntryMapInfo::__equal_range_multi(&raw mut (*this).__tree, __k))
    }
}
