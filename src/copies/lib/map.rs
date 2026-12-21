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
use crate::lib::algorithm::{UnwrapIterImplFalse, equal, equal_2};
use crate::lib::iterator::reverse_iterator;
use crate::lib::map::{
    CompilationPriorities, MapAstRawString, MapCaseClause, MapConstIteratorCaseClause,
    MapConstIteratorCodeEntryMapInfo, MapConstIteratorFieldInfo_2, MapConstIteratorI32I32,
    MapConstIteratorSourceTextModuleDescriptorEntry, MapConstIteratorUsizeUsize, MapConstIteratorWasmCodePtr,
    MapDelayedAssessments, MapF64, MapFieldInfo_2, MapI32I32ZoneAllocator, MapI32SlotKind, MapI32TopLevelLiveRange,
    MapI32U32, MapI32UnorderedSet, MapInlinedAllocation, MapIteratorAssessment, MapIteratorCodeEntryMapInfo,
    MapIteratorComputeStateFromManyPredecessorsVote, MapIteratorDelayedAssessments, MapIteratorFieldInfo_2,
    MapIteratorI32I32, MapIteratorI32SlotKind, MapIteratorI32TopLevelLiveRange, MapIteratorI32Usize,
    MapIteratorMovableLabel, MapIteratorOpIndex, MapIteratorPageMemoryRegion, MapIteratorRange,
    MapIteratorSourceTextModuleDescriptorEntry, MapIteratorStringConst, MapIteratorTask, MapIteratorUsizeMoveKey,
    MapIteratorUsizeUsize, MapIteratorWasmCodePtr, MapJitAllocation, MapLocation, MapMapRefZoneCompactSet,
    MapMeasureUnit, MapMovableLabel, MapNodeCodeAssemblerVariableImpl, MapOpIndex, MapPageMemoryRegion,
    MapPairZoneAllocator, MapRange, MapScript, MapStringBasicStringString, MapU32PairCallTargetVector, MapU32PairU8,
    MapU32U32, MapU32UsizeAllocator, MapU8, MapUsizeMoveKey, MapUsizeOpIndex, MapUsizeUsize, MapValueCompareAssessment,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer, MapValueCompareU32Vector, MapWasmCodePtr,
    MultimapCodeEntryMapInfo, MultimapI32, MultimapSourceTextModuleDescriptorEntry, MultimapTask, __map_const_iterator,
    __map_iterator, ne_tree_const_iterator,
};
use crate::lib::memory::{__static_fancy_pointer_cast, allocator};
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::string::string;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::{
    TreeConstIteratorAstRawString, TreeConstIteratorNodeValueType, TreeIteratorF64, TreeIteratorInlinedAllocation,
    TreeNodeAssessment, TreeNodeCodeEntryMapInfo, TreeNodeComputeStateFromManyPredecessorsVote,
    TreeNodeI32I32ValueType, TreeNodeI32Usize, TreeNodeJitAllocation, TreeNodeScript,
    TreeNodeSourceTextModuleDescriptorEntry, TreeNodeStringConst, TreeNodeU32UsizeValueType, TreeNodeUsizeUsize,
    __tree_const_iterator,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_2, forward_as_tuple_with_arg, tuple_0, tuple_1};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, PairSlotKindConst, pair};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::{AstRawStringComparer, SourceTextModuleDescriptorEntry};
use crate::src::base::vector::Vector;
use crate::src::common::code_memory_access::{JitAllocation, StlAllocator, eq};
use crate::src::compiler::backend::instruction::{InstructionOperand, RpoNumber};
use crate::src::compiler::backend::move_optimizer::MoveKey;
use crate::src::compiler::backend::register_allocator::{
    ComputeStateFromManyPredecessorsVote, TopLevelLiveRange, TopLevelLiveRangeComparator,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
use crate::src::compiler::code_assembler::CodeAssemblerVariableImpl;
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::inspector::string_16::String16;
use crate::src::maglev::maglev_ir::{InlinedAllocation, ValueNode};
use crate::src::maglev::maglev_range::Range;
use crate::src::regexp::regexp_ast::{CharacterClassStringLess, Tree};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::ZoneAllocator;
use rt::{Place as _, Ptr, Text as _};

impl MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer {
    #[inline]
    pub unsafe fn call(
        &self,
        __x: pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
        __y: pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>,
    ) -> bool {
        self.p().cast::<AstRawStringComparer>().call(__x.first, __y.first)
    }
}

impl MapValueCompareU32Vector {
    #[inline]
    pub unsafe fn call(self, __x: Ptr<pair<Vector<u32>, Ptr<Tree>>>, __y: Ptr<pair<Vector<u32>, Ptr<Tree>>>) -> bool {
        CharacterClassStringLess { _empty: 0 }.call(__x.first, __y.first)
    }

    #[inline]
    pub unsafe fn call_value(self, __x: Ptr<pair<Vector<u32>, Ptr<Tree>>>, __y: Vector<u32>) -> bool {
        CharacterClassStringLess { _empty: 0 }.call(__x.first, __y)
    }
}

impl MapValueCompareAssessment {
    #[inline]
    pub unsafe fn call(
        self,
        __x: Ptr<pair<InstructionOperand, Ptr<Assessment>>>,
        __y: Ptr<pair<InstructionOperand, Ptr<Assessment>>>,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(__x.first.p(), __y.first.p())
    }

    #[inline]
    pub unsafe fn call_value(
        self,
        __x: Ptr<pair<InstructionOperand, Ptr<Assessment>>>,
        __y: Ptr<InstructionOperand>,
    ) -> bool {
        OperandAsKeyLess { _empty: 0 }.call(__x.first.p(), __y)
    }
}

impl MapCaseClause {
    #[inline]
    pub unsafe fn rbegin(&self) -> reverse_iterator<MapConstIteratorCaseClause> { reverse_iterator::new(self.end()) }

    #[inline]
    pub unsafe fn contains(&self, __k: Ptr<i32>) -> bool { ne_tree_const_iterator(self.find(__k), self.end()) }
}

impl MapAstRawString {
    #[inline]
    pub unsafe fn cbegin(&self) -> __map_const_iterator<TreeConstIteratorAstRawString> { self.begin() }

    #[inline]
    pub unsafe fn cend(&self) -> __map_const_iterator<TreeConstIteratorAstRawString> { self.end() }
}

impl MapJitAllocation {
    #[inline]
    pub unsafe fn get_allocator(&self) -> StlAllocator<pair<usize, JitAllocation>> {
        self.__tree.__alloc::<StlAllocator<TreeNodeJitAllocation>, TreeNodeJitAllocation>()
    }

    #[inline]
    pub unsafe fn merge(&self, __source: Ptr<Self>) {
        rt::check!(eq(__source.get_allocator(), self.get_allocator()), __libcpp_verbose_abort(c"%s".as_ptr(), c"map:1358: libc++ Hardening assertion __source.get_allocator() == get_allocator() failed: merging container with incompatible allocator\n".as_ptr() as *mut i8));
        self.__tree.__node_handle_merge_unique(__source.__tree.p());
    }
}

impl MapPageMemoryRegion {
    #[inline]
    pub unsafe fn emplace_u8(
        &self,
        __args: Ptr<u8>,
        __args_2: Ptr<PageMemoryRegion>,
    ) -> pair<MapIteratorPageMemoryRegion, bool> {
        pair::<MapIteratorPageMemoryRegion, bool>::from_pair(
            self.__tree.__emplace_unique_page_memory_region(__args, __args_2),
        )
    }
}

impl MapI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn emplace_i32_i32_ref(&self, __args: Ptr<i32>, __args_2: Ptr<i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(self.__tree.__emplace_unique::<i32, Ptr<i32>, _>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_i32_i32(&self, __args: Ptr<i32>, __args_2: Ptr<i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(self.__tree.__emplace_unique::<i32, i32, _>(__args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_u32(&self, __args: Ptr<u32>, __args_2: Ptr<i32>) -> pair<MapIteratorI32I32, bool> {
        pair::<MapIteratorI32I32, bool>::from_pair(self.__tree.__emplace_unique_u32(__args, __args_2))
    }

    #[inline]
    pub unsafe fn lower_bound_mut(&self, __k: Ptr<i32>) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(self.__tree.__lower_bound_unique_mut(__k))
    }

    #[inline]
    pub unsafe fn lower_bound(&self, __k: Ptr<i32>) -> MapConstIteratorI32I32 {
        MapConstIteratorI32I32::from___value_type(self.__tree.__lower_bound_unique(__k))
    }

    #[inline]
    pub unsafe fn upper_bound_mut(&self, __k: Ptr<i32>) -> MapIteratorI32I32 {
        MapIteratorI32I32::from___value_type(self.__tree.__upper_bound_unique_mut(__k))
    }

    #[inline]
    pub unsafe fn upper_bound(&self, __k: Ptr<i32>) -> MapConstIteratorI32I32 {
        MapConstIteratorI32I32::from___value_type(self.__tree.__upper_bound_unique(__k))
    }

    pub unsafe fn at(&self, __k: Ptr<i32>) -> Ptr<i32> {
        let __child = self.__tree.__find_equal(__k).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".p());
        }
        __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>(*__child).__get_value().second.p()
    }
}

impl MapMovableLabel {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<u32>, __args_2: Ptr<Ptr<Zone>>) -> pair<MapIteratorMovableLabel, bool> {
        pair::<MapIteratorMovableLabel, bool>::from_pair(
            self.__tree.__emplace_unique::<Ptr<u32>, Ptr<Ptr<Zone>>, _>(__args, __args_2),
        )
    }
}

impl MapUsizeUsize {
    #[inline]
    pub unsafe fn emplace_usize_ref(
        &self,
        __args: Ptr<usize>,
        __args_2: Ptr<usize>,
    ) -> pair<MapIteratorUsizeUsize, bool> {
        pair::<MapIteratorUsizeUsize, bool>::from_pair(self.__tree.__emplace_unique_usize(__args, __args_2))
    }

    #[inline]
    pub unsafe fn erase(&self, __p: MapConstIteratorUsizeUsize) -> MapIteratorUsizeUsize {
        MapIteratorUsizeUsize::from___value_type(self.__tree.erase::<_, allocator<TreeNodeUsizeUsize>>(__p.__i))
    }

    #[inline]
    pub unsafe fn lower_bound_usize(&self, __k: Ptr<usize>) -> MapConstIteratorUsizeUsize {
        MapConstIteratorUsizeUsize::from___value_type(self.__tree.__lower_bound_unique_usize(__k))
    }
}

impl MapUsizeMoveKey {
    #[inline]
    pub unsafe fn emplace(&self, __args: Ptr<MoveKey>, __args_2: Ptr<i32>) -> pair<MapIteratorUsizeMoveKey, bool> {
        pair::<MapIteratorUsizeMoveKey, bool>::from_pair(
            self.__tree.__emplace_unique::<i32, _, MoveKey>(__args, __args_2),
        )
    }
}

impl MapI32TopLevelLiveRange {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<TopLevelLiveRange>>,
        __args_2: Ptr<i32>,
    ) -> pair<MapIteratorI32TopLevelLiveRange, bool> {
        pair::<MapIteratorI32TopLevelLiveRange, bool>::from_pair(
            self.__tree.__emplace_unique::<i32, _, TopLevelLiveRange>(__args, __args_2),
        )
    }
}

impl MapInlinedAllocation {
    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<InlinedAllocation>>,
        __args_2: Ptr<Ptr<Zone>>,
    ) -> pair<__map_iterator<TreeIteratorInlinedAllocation>, bool> {
        pair::<__map_iterator<TreeIteratorInlinedAllocation>, bool>::from_pair(
            self.__tree.__emplace_unique_inlined_allocation(__args, __args_2),
        )
    }
}

impl MapWasmCodePtr {
    #[inline]
    pub unsafe fn emplace_hint_wasm_code(
        &self,
        __p: MapConstIteratorWasmCodePtr,
        __args: Ptr<usize>,
        __args_2: Ptr<Ptr<WasmCode>>,
    ) -> MapIteratorWasmCodePtr {
        MapIteratorWasmCodePtr::from___value_type(
            self.__tree.__emplace_hint_unique_wasm_code(__p.__i, __args, __args_2).first,
        )
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn insert_pair_string(&self, __p: Ptr<pair<string, string>>) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair(self.__tree.__emplace_unique_string_value_type_3(__p))
    }

    #[inline]
    pub unsafe fn insert_string_basic_string_2(
        &self,
        __v: Ptr<pair<string, string>>,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair(self.__tree.__emplace_unique_string_value_type_2(__v))
    }

    #[inline]
    pub unsafe fn find_mut_string_basic_string(&self, __k: Ptr<string>) -> MapIteratorStringConst {
        MapIteratorStringConst::from___value_type(self.__tree.find_mut::<_, TreeNodeStringConst>(__k))
    }
}

impl MapI32SlotKind {
    #[inline]
    pub unsafe fn insert_slot_kind(&self, __p: Ptr<PairSlotKindConst>) -> pair<MapIteratorI32SlotKind, bool> {
        pair::<MapIteratorI32SlotKind, bool>::from_pair(self.__tree.__emplace_unique_slot_kind(__p))
    }
}

impl MapFieldInfo_2 {
    #[inline]
    pub unsafe fn insert_node(
        &self,
        __p: Ptr<pair<Ptr<Node>, LoadEliminationFieldInfo>>,
    ) -> pair<MapIteratorFieldInfo_2, bool> {
        pair::<MapIteratorFieldInfo_2, bool>::from_pair(
            self.__tree.__emplace_unique_6::<Ptr<pair<Ptr<Node>, LoadEliminationFieldInfo>>, Ptr<Node>>(__p),
        )
    }
}

impl MapPairZoneAllocator<InstructionOperand, Ptr<Assessment>, OperandAsKeyLess, TreeNodeAssessment> {
    #[inline]
    pub unsafe fn insert_instruction_operand(
        &self,
        __v: Ptr<pair<InstructionOperand, Ptr<Assessment>>>,
    ) -> pair<MapIteratorAssessment, bool> {
        pair::<MapIteratorAssessment, bool>::from_pair(
            self.__tree
                .__emplace_unique_5::<Ptr<pair<InstructionOperand, Ptr<Assessment>>>, _, InstructionOperand>(__v),
        )
    }
}

impl MapOpIndex {
    #[inline]
    pub unsafe fn insert_copy(&self, __v: Ptr<pair<OpIndex, OpIndex>>) -> pair<MapIteratorOpIndex, bool> {
        pair::<MapIteratorOpIndex, bool>::from_pair(
            self.__tree.__emplace_unique_5::<Ptr<pair<OpIndex, OpIndex>>, OpIndex>(__v),
        )
    }
}

impl
    MapPairZoneAllocator<
        Ptr<TopLevelLiveRange>,
        ComputeStateFromManyPredecessorsVote,
        TopLevelLiveRangeComparator,
        TreeNodeComputeStateFromManyPredecessorsVote,
    >
{
    #[inline]
    pub unsafe fn insert_pair_2(
        &self,
        __v: Ptr<pair<Ptr<TopLevelLiveRange>, ComputeStateFromManyPredecessorsVote>>,
    ) -> pair<MapIteratorComputeStateFromManyPredecessorsVote, bool> {
        pair::<MapIteratorComputeStateFromManyPredecessorsVote, bool>::from_pair(
            self.__tree.__emplace_unique_top_level_live_range(__v),
        )
    }
}

impl MapDelayedAssessments {
    #[inline]
    pub unsafe fn try_emplace_rpo_number(&self, __k: Ptr<RpoNumber>) -> pair<MapIteratorDelayedAssessments, bool> {
        pair::<MapIteratorDelayedAssessments, bool>::from_pair(
            self.__tree.__emplace_unique_piecewise_construct_t::<tuple_0>(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            ),
        )
    }
}

impl MapF64 {
    #[inline]
    pub unsafe fn try_emplace(
        &self,
        __k: Ptr<pair<i32, String16>>,
        __args: Ptr<f64>,
    ) -> pair<__map_iterator<TreeIteratorF64>, bool> {
        pair::<__map_iterator<TreeIteratorF64>, bool>::from_pair(
            self.__tree.__emplace_unique_tuple::<tuple_1<Ptr<f64>>>(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple(__args)),
            ),
        )
    }
}

impl MapRange {
    #[inline]
    pub unsafe fn insert_or_assign(&self, __k: Ptr<Ptr<ValueNode>>, __v: Ptr<Range>) -> pair<MapIteratorRange, bool> {
        let mut result = self.__tree.__emplace_unique::<Ptr<Range>, _, Ptr<ValueNode>>(__k, __v);
        let parts = result.p();
        let __iter = parts.first.p();
        let __inserted = parts.second.p();
        if !*__inserted {
            __iter.m().second = *__v;
        }
        pair::<MapIteratorRange, bool>::from_pair(result)
    }
}

impl MapUsizeOpIndex {
    #[inline]
    pub unsafe fn count(&self, __k: Ptr<OpIndex>) -> usize { self.__tree.__count_unique(__k) }
}

impl rt::Destroy for MapMeasureUnit {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapMeasureUnit) { MapMeasureUnit::destroy(&*this) }
}

impl rt::Destroy for MapI32UnorderedSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32UnorderedSet) { MapI32UnorderedSet::destroy(&*this) }
}

impl rt::Destroy for MapScript {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapScript) { MapScript::destroy_3::<allocator<TreeNodeScript>>(&*this) }
}

impl rt::Destroy for MapU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU8) { MapU8::destroy_5(&*this) }
}

impl rt::Destroy for MapI32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapI32U32) { MapI32U32::destroy_4(&*this) }
}

impl rt::Destroy for MapU32PairU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairU8) { MapU32PairU8::destroy(&*this) }
}

impl rt::Destroy for MapU32PairCallTargetVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32PairCallTargetVector) { MapU32PairCallTargetVector::destroy(&*this) }
}

impl rt::Destroy for MapU32U32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32U32) { MapU32U32::destroy_5(&*this) }
}

impl rt::Destroy for CompilationPriorities {
    #[inline(always)]
    unsafe fn destroy(this: *mut CompilationPriorities) { CompilationPriorities::destroy_4(&*this) }
}

impl rt::Destroy for MapU32UsizeAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapU32UsizeAllocator) {
        MapU32UsizeAllocator::destroy_3::<allocator<TreeNodeU32UsizeValueType>>(&*this)
    }
}

impl rt::Destroy for MapJitAllocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapJitAllocation) {
        MapJitAllocation::destroy_3::<StlAllocator<TreeNodeJitAllocation>>(&*this)
    }
}

impl rt::Destroy for MapLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapLocation) { MapLocation::destroy(&*this) }
}

impl MapNodeCodeAssemblerVariableImpl {
    pub unsafe fn index_copy_code_assembler_variable_impl(
        &self,
        __k: Ptr<Ptr<CodeAssemblerVariableImpl>>,
    ) -> Ptr<Ptr<Node>> {
        self.__tree
            .__emplace_unique_code_assembler_variable_impl(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

impl MapMeasureUnit {
    pub unsafe fn index(&self, __k: Ptr<string>) -> Ptr<MeasureUnit> {
        self.__tree
            .__emplace_unique_string_move(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}

#[inline]
pub unsafe fn eq_map_ref(__x: Ptr<MapMapRefZoneCompactSet>, __y: Ptr<MapMapRefZoneCompactSet>) -> bool {
    __x.size() == __y.size()
        && equal::<
            _,
            _,
            __map_const_iterator<TreeConstIteratorNodeValueType>,
            _,
            UnwrapIterImplFalse<__map_const_iterator<TreeConstIteratorNodeValueType>>,
            UnwrapIterImplFalse<__map_const_iterator<TreeConstIteratorNodeValueType>>,
        >(__x.begin(), __x.end(), __y.begin())
}

#[inline]
pub unsafe fn eq_field_info(__x: Ptr<MapFieldInfo_2>, __y: Ptr<MapFieldInfo_2>) -> bool {
    __x.size() == __y.size()
        && equal_2::<_, MapConstIteratorFieldInfo_2, UnwrapIterImplFalse<MapConstIteratorFieldInfo_2>>(
            __x.begin(),
            __x.end(),
            __y.begin(),
        )
}

impl MultimapSourceTextModuleDescriptorEntry {
    #[inline]
    pub unsafe fn construct_with_comp(
        &self,
        __comp: AstRawStringComparer,
        __a: ZoneAllocator<pair<Ptr<AstRawString>, Ptr<SourceTextModuleDescriptorEntry>>>,
    ) {
        self.__tree.construct_with_value(
            MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer::from_value(__comp),
            __a,
        );
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> MapIteratorSourceTextModuleDescriptorEntry {
        MapIteratorSourceTextModuleDescriptorEntry::from___value_type(
            self.__tree.begin_mut::<TreeNodeSourceTextModuleDescriptorEntry>(),
        )
    }

    #[inline]
    pub unsafe fn begin(&self) -> MapConstIteratorSourceTextModuleDescriptorEntry {
        MapConstIteratorSourceTextModuleDescriptorEntry::from___value_type(self.__tree.begin())
    }

    #[inline]
    pub unsafe fn end_mut(&self) -> MapIteratorSourceTextModuleDescriptorEntry {
        MapIteratorSourceTextModuleDescriptorEntry::from___value_type(
            self.__tree.end_mut::<TreeNodeSourceTextModuleDescriptorEntry>(),
        )
    }

    #[inline]
    pub unsafe fn end(&self) -> MapConstIteratorSourceTextModuleDescriptorEntry {
        MapConstIteratorSourceTextModuleDescriptorEntry::from___value_type(self.__tree.end())
    }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.__tree.size() }

    #[inline]
    pub unsafe fn emplace(
        &self,
        __args: Ptr<Ptr<AstRawString>>,
        __args_2: Ptr<Ptr<SourceTextModuleDescriptorEntry>>,
    ) -> MapIteratorSourceTextModuleDescriptorEntry {
        MapIteratorSourceTextModuleDescriptorEntry::from___value_type(self.__tree.__emplace_multi(__args, __args_2))
    }

    #[inline]
    pub unsafe fn erase(
        &self,
        __p: MapIteratorSourceTextModuleDescriptorEntry,
    ) -> MapIteratorSourceTextModuleDescriptorEntry {
        MapIteratorSourceTextModuleDescriptorEntry::from___value_type(
            self.__tree.erase(__tree_const_iterator::from___tree_iterator(__p.__i)),
        )
    }
}

impl MultimapCodeEntryMapInfo {
    #[inline]
    pub unsafe fn begin(&self) -> MapConstIteratorCodeEntryMapInfo {
        MapConstIteratorCodeEntryMapInfo::from___value_type(self.__tree.begin::<TreeNodeCodeEntryMapInfo>())
    }

    #[inline]
    pub unsafe fn end(&self) -> MapConstIteratorCodeEntryMapInfo {
        MapConstIteratorCodeEntryMapInfo::from___value_type(self.__tree.end::<TreeNodeCodeEntryMapInfo>())
    }

    #[inline]
    pub unsafe fn erase(&self, __p: MapIteratorCodeEntryMapInfo) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(
            self.__tree
                .erase::<_, allocator<TreeNodeCodeEntryMapInfo>>(__tree_const_iterator::from___tree_iterator(__p.__i)),
        )
    }

    #[inline]
    pub unsafe fn erase_usize(
        &self,
        __f: MapConstIteratorCodeEntryMapInfo,
        __l: MapConstIteratorCodeEntryMapInfo,
    ) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(
            self.__tree.erase_with___tree_const_iterator::<_, allocator<TreeNodeCodeEntryMapInfo>>(__f.__i, __l.__i),
        )
    }

    #[inline]
    pub unsafe fn upper_bound(&self, __k: Ptr<usize>) -> MapIteratorCodeEntryMapInfo {
        MapIteratorCodeEntryMapInfo::from___value_type(self.__tree.__upper_bound_multi(__k))
    }

    #[inline]
    pub unsafe fn equal_range(
        &self,
        __k: Ptr<usize>,
    ) -> pair<MapIteratorCodeEntryMapInfo, MapIteratorCodeEntryMapInfo> {
        pair::from_pair_4(self.__tree.__equal_range_multi(__k))
    }
}

impl MultimapI32 {
    #[inline]
    pub unsafe fn insert(&self, __p: pair<usize, i32>) -> MapIteratorI32Usize {
        MapIteratorI32Usize::from___value_type(self.__tree.__emplace_multi::<pair<usize, i32>, _>(__p))
    }

    #[inline]
    pub unsafe fn find(&self, __k: Ptr<usize>) -> MapIteratorI32Usize {
        MapIteratorI32Usize::from___value_type(self.__tree.find_mut::<_, TreeNodeI32Usize>(__k))
    }
}

impl MultimapTask {
    #[inline]
    pub unsafe fn erase(&self, __p: MapIteratorTask) -> MapIteratorTask {
        MapIteratorTask::from___value_type(
            self.__tree.erase_tree_const_iterator(__tree_const_iterator::from___tree_iterator(__p.__i)),
        )
    }
}
