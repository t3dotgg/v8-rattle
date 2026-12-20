// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use std::ptr;
use crate::lib::{iterator, map, tree};
use crate::lib::functional::{LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorAssessment, LazySynthThreeWayComparatorAssessmentPair,
    LazySynthThreeWayComparatorCodeEntryMapInfo, LazySynthThreeWayComparatorI32I32I32,
    LazySynthThreeWayComparatorI8CharTraitsMeasureUnit, LazySynthThreeWayComparatorI8CharTraitsStringBasicString,
    LazySynthThreeWayComparatorJitAllocationUsize, LazySynthThreeWayComparatorJitAllocationUsizeConst,
    LazySynthThreeWayComparatorMeasureUnit, LazySynthThreeWayComparatorNodeCodeAssemblerVariableImpl,
    LazySynthThreeWayComparatorNodeCodeAssemblerVariableImplPair, LazySynthThreeWayComparatorPageMemoryRegionStrConst,
    LazySynthThreeWayComparatorPageMemoryRegionVoid, LazySynthThreeWayComparatorStringConst,
    LazySynthThreeWayComparatorTree, LazySynthThreeWayComparatorU32Vector,
    LazySynthThreeWayComparatorUsizeOpIndexOpIndex, LazySynthThreeWayComparatorUsizeUsizeUsize,
    MapConstIteratorAssessment, MapIteratorJitAllocation, MapValueCompareJitAllocationUsize,
    MapValueComparePageMemoryRegionVoid, MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    MapValueCompareU32PairU32CallTargetVector, __map_iterator, eq, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{
    UniquePtrBlockTreeNode, UniquePtrLiveRange, UniquePtrSlotKind, UniquePtrStringTreeNode,
    UniquePtrStringValueTypeString, UniquePtrU16Allocator, UniquePtrUsizeTreeNodeAllocator, __construct_at_ref_3,
    __construct_at_ref_tuple_i32, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator,
    allocator_traits, unique_ptr_2,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::icu::source::i18n::unicode::measunit::MeasureUnit;
use crate::lib::tree::{
    TreeAssessment, TreeBlock, TreeBranchCondition, TreeCalendar, TreeCodeEntryMapInfo,
    TreeComputeStateFromManyPredecessorsVote, TreeDateTimePatternGenerator, TreeDeleterBlockCmp,
    TreeDeleterBranchCondition, TreeDeleterCalendar, TreeDeleterDateTimePatternGenerator, TreeDeleterFieldInfo,
    TreeDeleterFieldInfo_2, TreeDeleterFieldOrElementValue, TreeDeleterMapRefZoneCompactSet, TreeDeleterMeasureUnit,
    TreeDeleterNodePersistentMapI32, TreeDeleterNodePersistentMapNode, TreeDeleterNodePersistentMapU32,
    TreeDeleterNodeVariable, TreeDeleterNodeWithType, TreeDeleterSimpleDateFormat, TreeDeleterStringBasicStringString,
    TreeDeleterStringConst, TreeDeleterU16, TreeDeleterUsizeUsizeAllocator, TreeDisassemblyCollectorImpl,
    TreeFieldInfo, TreeFieldInfo_2, TreeFieldOrElementValue, TreeI32I32Allocator, TreeI32I32ZoneAllocator,
    TreeI32SlotKind, TreeI32ValueNode, TreeI32ZoneIntAllocator, TreeI8CharTraitsString, TreeI8CharTraitsStringView,
    TreeI8UniqueArray, TreeIteratorTree, TreeJitAllocation, TreeLiveRange, TreeMapRefZoneCompactSet, TreeMeasureUnit,
    TreeNodeAssessment, TreeNodeBoolU32, TreeNodeBranchCondition, TreeNodeCodeAssemblerVariableImpl,
    TreeNodeCodeEntryMapInfo, TreeNodeComputeStateFromManyPredecessorsVote, TreeNodeFieldInfo, TreeNodeFieldInfo_2,
    TreeNodeFieldOrElementValue, TreeNodeI32I32ValueType, TreeNodeI32ZoneList, TreeNodeI8UniqueArray,
    TreeNodeJitAllocation, TreeNodeJumpInfo, TreeNodeMapRefZoneCompactSet, TreeNodeMeasureUnit,
    TreeNodeNodeCodeAssemblerVariableImpl, TreeNodeNodePersistentMapI32, TreeNodeNodePersistentMapNodeFieldInfo,
    TreeNodeNodePersistentMapU32, TreeNodeNodeVariable, TreeNodeNodeWithType, TreeNodePageMemoryRegion,
    TreeNodePerContextData, TreeNodePersistentMapI32, TreeNodePersistentMapNodeFieldInfo, TreeNodePersistentMapU32,
    TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeStringConst, TreeNodeTree, TreeNodeU32PairCallTargetVector,
    TreeNodeU32U32, TreeNodeU32UsizePair, TreeNodeU8, TreeNodeUsizeOpIndex, TreeNodeUsizeString, TreeNodeUsizeUsize,
    TreeNodeVariable, TreeNodeWasmCode, TreeNodeWithType, TreeOpIndexZoneAllocator, TreePageMemoryRegion,
    TreePerContextData, TreeSegmentedTableSegment_2, TreeSimpleDateFormat,
    TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStringBasicStringString, TreeStringConst, TreeTree,
    TreeU16, TreeU32PairCallTargetVector, TreeU32U32Pair, TreeU8ValueType, TreeUsizeOpIndex, TreeUsizeUsize,
    TreeUsizeUsizeValueType, TreeWasmCodePtr, __tree, __tree_const_iterator, __tree_end_node, __tree_iterator,
    __tree_max, __tree_min, __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
    eq_tree_const_iterator,
};
use crate::lib::tuple::{tuple_0, tuple_1, tuple_1_2};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    PairCodeAssemblerVariableImplValueType, PairLiveRange, PairSlotKindConst, PairStrValueType,
    PairString16ConstDisassemblyCollectorImpl, PairStringBasicStringCalendar,
    PairStringBasicStringDateTimePatternGenerator, PairStringBasicStringSimpleDateFormat,
    PairStringValueTypeMeasureUnit, PairStringValueTypeStringBasicString, PairUsizeValueTypeUsizeValueType,
    PairUsizeValueTypeWasmCodePtr, __default_three_way_comparator, __default_three_way_comparator_2,
    __lazy_compare_result, __lazy_synth_three_way_comparator, __lazy_synth_three_way_comparator_2,
    __try_key_extraction_closure, __try_key_extraction_closure_2, __try_key_extraction_closure_3,
    __try_key_extraction_tuple, pair, piecewise_construct_t, swap_mut, swap_mut_5,
};
use crate::opaque::{
    ValueTypeCalendar, ValueTypeDateTimePatternGenerator, ValueTypeDisassemblyCollectorImpl, ValueTypeI32,
    ValueTypeSimpleDateFormat, __value_type,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::SourceTextModuleDescriptorEntry;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtin;
use crate::src::common::code_memory_access::{JitAllocation, StlAllocator};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::register_allocator::{
    ComputeStateFromManyPredecessorsVote, LiveRange, TopLevelLiveRange, UnhandledLiveRangeOrdering,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
use crate::src::compiler::branch_elimination::BranchCondition;
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::csa_load_elimination::CsaLoadEliminationFieldInfo;
use crate::src::compiler::escape_analysis::Variable;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::load_elimination::LoadEliminationFieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::persistent_map::PersistentMap;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::wasm_gc_operator_reducer::NodeWithType;
use crate::src::compiler::wasm_load_elimination::FieldOrElementValue;
use crate::src::copies::lib::memory::{
    __construct_at_piecewise_construct_t_i32_tuple, __construct_at_piecewise_construct_t_string_move,
    __construct_at_piecewise_construct_t_u32, __construct_at_slot_kind_ref, __construct_at_str_pair,
    __construct_at_top_level_live_range, __construct_at_u8_ref,
};
use crate::src::copies::lib::tuple::TupleValueNode;
use crate::src::copies::lib::utility::{__try_key_extraction_string_const, __try_key_extraction_string_string};
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::segmented_table::SegmentedTableSegment;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_allocator::ZoneAllocator;
use crate::src::zone::zone_compact_set::ZoneCompactSet;
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

impl TreeNodeStringConst {
    #[inline]
    pub unsafe fn construct_string_value_type_string_const(
        this: *mut Self,
        __na: allocator<Self>,
        __args: *mut pair<*const i8, *const i8>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_value_type_string_const(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeMeasureUnit {
    #[inline]
    pub unsafe fn construct_string_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_allocator_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeI32I32ValueType {
    #[inline]
    pub unsafe fn construct_i32_move(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_allocator_move(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl TreeNodeJumpInfo {
    #[inline]
    pub unsafe fn construct_i32_tuple(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_i32_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodePerContextData {
    #[inline]
    pub unsafe fn construct_i32_tuple(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const i32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::construct_allocator_tuple_pair_2(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl TreeNodeU32UsizePair {
    #[inline]
    pub unsafe fn construct_usize_pair(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut pair<usize, usize>>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_ref_tuple(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeUsizeString {
    #[inline]
    pub unsafe fn construct_string_tuple_usize_2(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const string>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_string_allocator_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl __tree_node<ValueTypeI32, PairSlotKindConst> {
    #[inline]
    pub unsafe fn construct_slot_kind(
        this: *mut Self,
        __na: *mut ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>,
        __args: *mut PairSlotKindConst,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<__tree_node<ValueTypeI32, PairSlotKindConst>>>::construct(
            __na,
            Self::__get_value(this),
            __args,
        );
    }
}

impl TreeNodeU8 {
    #[inline]
    pub unsafe fn construct_i32(this: *mut Self, __na: allocator<Self>, __args: u8, __args_2: i32) {
        let made = __tree_node_base::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__tree_node_base, __is_black) + size_of::<bool>(),
        );
        allocator_traits::<allocator<Self>>::construct_with_2_args::<
            pair<u8, u8>,
            *mut u8,
            i32,
            allocator<Self>,
            u8,
            i32,
        >(__na, Self::__get_value(this), __args, __args_2);
    }
}

impl TreeNodeBoolU32 {
    #[inline]
    pub unsafe fn construct_u32_move(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1_2<*mut u32>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_ref_move(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeI8UniqueArray {
    #[inline]
    pub unsafe fn construct_u32(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const u32>,
        __args_3: tuple_1_2<*mut usize>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_u32_value_type(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeComputeStateFromManyPredecessorsVote {
    #[inline]
    pub unsafe fn construct_top_level_live_range(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_move_ref(__na, Self::__get_value(this), __args);
    }
}

impl TreeNodeUsizeOpIndex {
    #[inline]
    pub unsafe fn construct_op_index(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const OpIndex>,
        __args_3: tuple_0,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_ref_tuple_6(
            __na,
            Self::__get_value(this),
            __args,
            __args_2,
            __args_3,
        );
    }
}

impl TreeNodeI32ZoneList {
    #[inline]
    pub unsafe fn construct_capture(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: piecewise_construct_t,
        __args_2: tuple_1<*const *mut Capture>,
        __args_3: tuple_1_2<*mut *mut ZoneList<i32>>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_with_3_args_ref::<
            _,
            _,
            _,
            _,
            _,
            *const *mut Capture,
            *mut *mut ZoneList<i32>,
        >(__na, Self::__get_value(this), __args, __args_2, __args_3);
    }
}

impl __tree_node_destructor<allocator<TreeNodeMeasureUnit>> {
    #[inline]
    pub unsafe fn call_measure_unit(this: *mut Self, __p: *mut TreeNodeMeasureUnit) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<TreeNodeMeasureUnit>>::destroy_string_value_type(
                *(*this).__na,
                TreeNodeMeasureUnit::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>> {
    #[inline]
    pub unsafe fn call_calendar(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>>::destroy_string_value_type(*(*this).__na, __tree_node::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl
    __tree_node_destructor<
        allocator<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
    >
{
    #[inline]
    pub unsafe fn call_date_time_pattern_generator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<
                allocator<
                    __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
                >,
            >::destroy_string_value_type(*(*this).__na, __tree_node::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl __tree_node_destructor<allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>> {
    #[inline]
    pub unsafe fn call_simple_date_format(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>>::destroy_string_value_type(*(*this).__na, __tree_node::__get_value(__p));
        }
        if !__p.is_null() {
            allocator_traits::deallocate((*this).__na, __p, 1);
        }
    }
}

impl TreeDeleterMeasureUnit {
    #[inline]
    pub unsafe fn call_measure_unit(this: *mut Self, __ptr: *mut TreeNodeMeasureUnit) {
        if __ptr.is_null() {
            return;
        }
        Self::call_measure_unit(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeMeasureUnit>((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<TreeNodeMeasureUnit>>::destroy_string_value_type(
            *(*this).__alloc,
            TreeNodeMeasureUnit::__get_value(__ptr),
        );
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_measure_unit(this, __static_fancy_pointer_cast::<_, TreeNodeMeasureUnit>(right));
    }
}

impl TreeDeleterCalendar {
    #[inline]
    pub unsafe fn call_calendar(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_calendar(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>(
                (*(__ptr as *mut __tree_end_node)).__left,
            ),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>>::destroy_string_value_type(*(*this).__alloc, __tree_node::__get_value(__ptr));
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_calendar(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>(right),
        );
    }
}

impl TreeDeleterDateTimePatternGenerator {
    #[inline]
    pub unsafe fn call_date_time_pattern_generator(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_date_time_pattern_generator(
            this,
            __static_fancy_pointer_cast::<
                _,
                __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<
            allocator<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>,
        >::destroy_string_value_type(*(*this).__alloc, __tree_node::__get_value(__ptr));
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_date_time_pattern_generator(
            this,
            __static_fancy_pointer_cast::<
                _,
                __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
            >(right),
        );
    }
}

impl TreeDeleterSimpleDateFormat {
    #[inline]
    pub unsafe fn call_simple_date_format(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_simple_date_format(
            this,
            __static_fancy_pointer_cast::<
                _,
                __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>>::destroy_string_value_type(*(*this).__alloc, __tree_node::__get_value(__ptr));
        allocator_traits::deallocate((*this).__alloc, __ptr, 1);
        Self::call_simple_date_format(
            this,
            __static_fancy_pointer_cast::<
                _,
                __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
            >(right),
        );
    }
}

impl __tree<WeakCallbackItem, OldToNewRememberedSetStruct, allocator<WeakCallbackItem>> {
    #[inline]
    pub unsafe fn value_comp_mut_weak_callback_item(this: *mut Self) -> *const OldToNewRememberedSetStruct {
        &raw mut (*this).__begin_node as *const OldToNewRememberedSetStruct
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut(
        this: *mut Self,
        __v: *const WeakCallbackItem,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<WeakCallbackItem, WeakCallbackItem>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_mut_weak_callback_item(this);
        let comp =
            __lazy_synth_three_way_comparator_2::<OldToNewRememberedSetStruct, WeakCallbackItem>::new(transparent);
        loop {
            let comp_res =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __v, __tree_node::__get_value(nd));
            if __lazy_compare_result::__less(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, __tree_node<WeakCallbackItem, WeakCallbackItem>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::__greater(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<_, __tree_node<WeakCallbackItem, WeakCallbackItem>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        Self::destroy_with_nd_measure_unit(this, Self::__root::<TreeNodeMeasureUnit>(this));
    }

    #[inline]
    pub unsafe fn __emplace_unique_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> PairStringValueTypeMeasureUnit {
        __try_key_extraction_string_const(
            move |__key: *const string,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeMeasureUnit {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<_, LazySynthThreeWayComparatorI8CharTraitsMeasureUnit>(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeMeasureUnit>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>, h = Self::__construct_node_string_move(this, __args2, __args2_2, __args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeMeasureUnit::with_u1(
                    __tree_iterator::<__value_type<string, MeasureUnit>, *mut TreeNodeMeasureUnit>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const string>,
                  __args2_3: *mut tuple_0|
                  -> PairStringValueTypeMeasureUnit {
                rt::scoped!(unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>, h = Self::__construct_node_string_move(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<_, LazySynthThreeWayComparatorMeasureUnit>(
                        this,
                        TreeNodeMeasureUnit::__get_value(unique_ptr_2::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeMeasureUnit>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeMeasureUnit::with_u1(
                    __tree_iterator::<__value_type<string, MeasureUnit>, *mut TreeNodeMeasureUnit>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_measure_unit(this: *mut Self, __nd: *mut TreeNodeMeasureUnit) {
        TreeDeleterMeasureUnit::call_measure_unit(
            &mut TreeDeleterMeasureUnit::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeMeasureUnit>),
            __nd,
        );
    }

    pub unsafe fn __construct_node_string_move(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const string>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeMeasureUnit>>(this);
        let mut h =
            <unique_ptr_2<TreeNodeMeasureUnit, __tree_node_destructor<allocator<TreeNodeMeasureUnit>>>>::with_ptr_move(
                allocator_traits::allocate::<TreeNodeMeasureUnit>(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_string_move(
            unique_ptr_2::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeCalendar {
    #[inline]
    pub unsafe fn destroy_calendar(this: *mut Self) {
        Self::destroy_with_nd_calendar(
            this,
            Self::__root::<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_calendar(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>,
    ) {
        TreeDeleterCalendar::call_calendar(
            &mut TreeDeleterCalendar::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeCalendar, PairStringBasicStringCalendar>>,
            ),
            __nd,
        );
    }
}

impl TreeDateTimePatternGenerator {
    #[inline]
    pub unsafe fn destroy_date_time_pattern_generator(this: *mut Self) {
        Self::destroy_with_nd_date_time_pattern_generator(
            this,
            Self::__root::<__tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>>(
                this,
            ),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_date_time_pattern_generator(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
    ) {
        TreeDeleterDateTimePatternGenerator::call_date_time_pattern_generator(
            &mut TreeDeleterDateTimePatternGenerator::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<
                        __tree_node<ValueTypeDateTimePatternGenerator, PairStringBasicStringDateTimePatternGenerator>,
                    >,
            ),
            __nd,
        );
    }
}

impl TreeSimpleDateFormat {
    #[inline]
    pub unsafe fn destroy_simple_date_format(this: *mut Self) {
        Self::destroy_with_nd_simple_date_format(
            this,
            Self::__root::<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>(this),
        );
    }

    #[inline]
    pub unsafe fn destroy_with_nd_simple_date_format(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>,
    ) {
        TreeDeleterSimpleDateFormat::call_simple_date_format(
            &mut TreeDeleterSimpleDateFormat::new(
                &raw mut (*this).__begin_node
                    as *mut allocator<__tree_node<ValueTypeSimpleDateFormat, PairStringBasicStringSimpleDateFormat>>,
            ),
            __nd,
        );
    }
}

impl TreePageMemoryRegion {
    #[inline]
    pub unsafe fn __emplace_unique_page_memory_region(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> PairStrValueType {
        __try_key_extraction_closure_2::<*const u8, _, _, _, _, _, _, _, _>(
            move |__key: *const *const u8,
                  __args2: *mut *mut u8,
                  __args2_2: *mut *mut PageMemoryRegion|
                  -> PairStrValueType {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    _,
                    MapValueComparePageMemoryRegionVoid,
                    *const u8,
                    LazySynthThreeWayComparatorPageMemoryRegionVoid,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodePageMemoryRegion>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>, h = Self::__construct_node_2::<*mut u8, *mut *mut PageMemoryRegion, _, _, unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>, _>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairStrValueType::with_u1(__tree_iterator::<__value_type<*const u8, *mut PageMemoryRegion>, *mut TreeNodePageMemoryRegion>::with___tree_node(r), inserted)
            },
            move |__args2: *mut u8, __args2_2: *mut PageMemoryRegion| -> PairStrValueType {
                rt::scoped!(unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>, h = Self::__construct_node_2::<*mut u8, *mut *mut PageMemoryRegion, _, _, unique_ptr_2<TreeNodePageMemoryRegion, __tree_node_destructor<allocator<TreeNodePageMemoryRegion>>>, _>(this, __args2, __args2_2));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_3::<
                    _,
                    MapValueComparePageMemoryRegionVoid,
                    *const u8,
                    LazySynthThreeWayComparatorPageMemoryRegionStrConst,
                >(
                    this,
                    TreeNodePageMemoryRegion::__get_value(unique_ptr_2::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodePageMemoryRegion>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairStrValueType::with_u1(__tree_iterator::<__value_type<*const u8, *mut PageMemoryRegion>, *mut TreeNodePageMemoryRegion>::with___tree_node(r), inserted)
            },
            __args,
            __args_2,
        )
    }
}

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __emplace_unique_string_value_type(
        this: *mut Self,
        __args: *mut pair<string, string>,
    ) -> PairStringValueTypeStringBasicString {
        __try_key_extraction_string_string(
            move |__key: *const string, __args2: *mut pair<string, string>| -> PairStringValueTypeStringBasicString {
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<_, LazySynthThreeWayComparatorI8CharTraitsStringBasicString, ()>(
                        this, __key,
                    );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(
                        UniquePtrStringValueTypeString,
                        h = Self::__construct_node_string_pair_move::<UniquePtrStringValueTypeString>(this, __args2)
                    );
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringValueTypeString::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrStringValueTypeString::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: *mut pair<string, string>| -> PairStringValueTypeStringBasicString {
                rt::scoped!(
                    UniquePtrStringValueTypeString,
                    h = Self::__construct_node_string_pair_move::<UniquePtrStringValueTypeString>(this, __args2)
                );
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_mut::<_, LazySynthThreeWayComparatorStringConst, ()>(
                        this,
                        TreeNodeStringConst::__get_value(UniquePtrStringValueTypeString::arrow(&raw const h)),
                    );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeStringConst>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringValueTypeString::get(
                            &raw const h,
                        )),
                    );
                    r = UniquePtrStringValueTypeString::release(&raw mut h);
                    inserted = true;
                }
                PairStringValueTypeStringBasicString::with_u1(
                    __tree_iterator::<__value_type<string, string>, *mut TreeNodeStringConst>::with___tree_node(r),
                    inserted,
                )
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __assign_value(__lhs: *mut pair<string, string>, __rhs: *const pair<string, string>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        string::assign_str_str_2(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        string::assign_str_str_2(&raw mut (*__lhs).second, &raw const (*__rhs).second);
    }

    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_string_map_value_compare(
        this: *mut Self,
        __src: *mut TreeNodeStringConst,
        __construct: impl Fn(*const pair<string, string>) -> UniquePtrStringValueTypeString + Copy,
    ) -> *mut TreeNodeStringConst {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(UniquePtrStringValueTypeString, new_node = __construct(TreeNodeStringConst::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>, left = <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringBasicStringString>>::with_ptr_move(Self::__construct_from_tree_string_map_value_compare(this, __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterStringBasicStringString::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeStringConst>)));
        let right = Self::__construct_from_tree_string_map_value_compare(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrStringValueTypeString::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeStringConst,
        __src: *mut TreeNodeStringConst,
        __assign: impl Fn(*mut pair<string, string>, *const pair<string, string>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeStringConst) -> *mut TreeNodeStringConst + Copy,
    ) -> *mut TreeNodeStringConst {
        if __src.is_null() {
            Self::destroy_with_nd_value_type(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeStringConst::__get_value(__dest), TreeNodeStringConst::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeStringConst =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeStringConst>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__dest as *mut __tree_node_base)).__right),
                    __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_node_base)).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeStringConst =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeStringConst>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeNodeCodeAssemblerVariableImpl {
    #[inline]
    pub unsafe fn __emplace_unique_code_assembler_variable_impl(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
        __args_3: *mut tuple_0,
    ) -> PairCodeAssemblerVariableImplValueType {
        __try_key_extraction_tuple::<*mut CodeAssemblerVariableImpl, _, tuple_0, _, _, *mut Node, _, _, _, _>(
            move |__key: *const *mut CodeAssemblerVariableImpl,
                  __args2: *const piecewise_construct_t,
                  __args2_2: *mut tuple_1<*const *mut CodeAssemblerVariableImpl>,
                  __args2_3: *mut tuple_0|
                  -> PairCodeAssemblerVariableImplValueType {
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    *mut CodeAssemblerVariableImpl,
                    LazySynthThreeWayComparatorNodeCodeAssemblerVariableImpl,
                    ImplComparator,
                    *mut CodeAssemblerVariableImpl,
                >(this, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeNodeCodeAssemblerVariableImpl>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeNodeCodeAssemblerVariableImpl, __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const *mut CodeAssemblerVariableImpl>, TreeNodeNodeCodeAssemblerVariableImpl>(this, *__args2, *__args2_2, *__args2_3));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairCodeAssemblerVariableImplValueType::with_u1(
                    __tree_iterator::<
                        __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
                        *mut TreeNodeNodeCodeAssemblerVariableImpl,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: piecewise_construct_t,
                  __args2_2: tuple_1<*const *mut CodeAssemblerVariableImpl>,
                  __args2_3: tuple_0|
                  -> PairCodeAssemblerVariableImplValueType {
                rt::scoped!(unique_ptr_2<TreeNodeNodeCodeAssemblerVariableImpl, __tree_node_destructor<allocator<TreeNodeNodeCodeAssemblerVariableImpl>>>, h = Self::__construct_node_tuple_tuple_3::<tuple_1<*const *mut CodeAssemblerVariableImpl>, TreeNodeNodeCodeAssemblerVariableImpl>(this, __args2, __args2_2, __args2_3));
                let pair { first: __parent, second: __child } = Self::__find_equal_mut_7::<
                    pair<*mut CodeAssemblerVariableImpl, *mut Node>,
                    LazySynthThreeWayComparatorNodeCodeAssemblerVariableImplPair,
                    ImplComparator,
                    *mut CodeAssemblerVariableImpl,
                >(
                    this,
                    TreeNodeNodeCodeAssemblerVariableImpl::__get_value(unique_ptr_2::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeNodeCodeAssemblerVariableImpl>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairCodeAssemblerVariableImplValueType::with_u1(
                    __tree_iterator::<
                        __value_type<*mut CodeAssemblerVariableImpl, *mut Node>,
                        *mut TreeNodeNodeCodeAssemblerVariableImpl,
                    >::with___tree_node(r),
                    inserted,
                )
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeWasmCodePtr {
    #[inline]
    pub unsafe fn __emplace_hint_unique_usize(
        this: *mut Self,
        __p: __tree_const_iterator<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>,
        __args: *mut usize,
        __args_2: *mut *mut WasmCode,
    ) -> PairUsizeValueTypeWasmCodePtr {
        __try_key_extraction_closure::<usize, _, _, _, _, _, _, _, _>(
            move |__key: *const usize,
                  __args2: *mut usize,
                  __args2_2: *mut *mut WasmCode|
                  -> PairUsizeValueTypeWasmCodePtr {
                let mut dummy = ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } =
                    Self::__find_equal_tree_const_iterator(this, __p, &raw mut dummy, __key);
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeWasmCode>(*__child);
                let mut inserted = false;
                if (*__child).is_null() {
                    rt::scoped!(unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>, h = Self::__construct_node_2::<usize, *mut *mut WasmCode, _, _, unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>, _>(this, *__args2, *__args2_2));
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                    inserted = true;
                }
                PairUsizeValueTypeWasmCodePtr::with_u1(
                    __tree_iterator::<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>::with___tree_node(r),
                    inserted,
                )
            },
            move |__args2: usize, __args2_2: *mut WasmCode| -> PairUsizeValueTypeWasmCodePtr {
                rt::scoped!(unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>, h = Self::__construct_node_2::<usize, *mut *mut WasmCode, _, _, unique_ptr_2<TreeNodeWasmCode, __tree_node_destructor<allocator<TreeNodeWasmCode>>>, _>(this, __args2, __args2_2));
                let mut dummy = ptr::null_mut::<__tree_node_base>();
                let pair { first: __parent, second: __child } = Self::__find_equal_tree_const_iterator(
                    this,
                    __p,
                    &raw mut dummy,
                    TreeNodeWasmCode::__get_value(unique_ptr_2::arrow(&raw const h)),
                );
                let mut r = __static_fancy_pointer_cast::<_, TreeNodeWasmCode>(*__child);
                if (*__child).is_null() {
                    Self::__insert_node_at(
                        this,
                        __parent,
                        __child,
                        __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
                    );
                    r = unique_ptr_2::release(&raw mut h);
                }
                PairUsizeValueTypeWasmCodePtr::with_u1(
                    __tree_iterator::<__value_type<usize, *mut WasmCode>, *mut TreeNodeWasmCode>::with___tree_node(r),
                    (*__child).is_null(),
                )
            },
            __args,
            __args_2,
        )
    }
}

impl TreeJitAllocation {
    #[inline]
    pub unsafe fn __insert_range_unique(
        this: *mut Self,
        mut __first: MapIteratorJitAllocation,
        __last: MapIteratorJitAllocation,
    ) {
        if eq(__first, __last) {
            return;
        }
        if Self::__root::<TreeNodeJitAllocation>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                    &mut rt::scoped(Self::__construct_node_6::<StlAllocator<TreeNodeJitAllocation>>(
                        this,
                        MapIteratorJitAllocation::deref(&raw const __first),
                    ))
                    .0,
                )),
            );
            MapIteratorJitAllocation::inc(&raw mut __first);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(Self::__root::<
                TreeNodeJitAllocation,
            >(this))));
        while ne(__first, __last) {
            __try_key_extraction_closure_3::<usize, _, _>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const usize, __val: *mut pair<usize, JitAllocation>| {
                        if (*Self::value_comp_mut(this))
                            .call_value(TreeNodeJitAllocation::__get_value(*max_node), *__key)
                        {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, nd = Self::__construct_node_6::<StlAllocator<TreeNodeJitAllocation>>(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, nd = Self::__construct_node_6::<StlAllocator<TreeNodeJitAllocation>>(this, __val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *mut pair<usize, JitAllocation>| {
                        rt::scoped!(unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>, nd = Self::__construct_node_6::<StlAllocator<TreeNodeJitAllocation>>(this, __val));
                        if (*Self::value_comp_mut(this)).call_pair(
                            TreeNodeJitAllocation::__get_value(*max_node),
                            TreeNodeJitAllocation::__get_value(unique_ptr_2::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } =
                                Self::__find_equal_mut::<_, LazySynthThreeWayComparatorJitAllocationUsizeConst, ()>(
                                    this,
                                    TreeNodeJitAllocation::__get_value(unique_ptr_2::arrow(&raw const nd)),
                                );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                MapIteratorJitAllocation::deref(&raw const __first),
            );
            MapIteratorJitAllocation::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl(this: *const Self, __v: *const usize) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeJitAllocation>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorJitAllocationUsize::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorJitAllocationUsize::call_2(
                &raw const comp,
                *__v,
                TreeNodeJitAllocation::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ =
                    __static_fancy_pointer_cast::<_, TreeNodeJitAllocation>((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    pub unsafe fn __find_equal_tree_const_iterator(
        this: *mut Self,
        __hint: __tree_const_iterator<__value_type<usize, JitAllocation>, *mut TreeNodeJitAllocation>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const usize,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(Self::end_mut::<TreeNodeJitAllocation>(this)),
        ) || (*Self::value_comp_mut(this))
            .call_value_value(*__v, __tree_const_iterator::deref::<pair<usize, JitAllocation>>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(Self::begin_mut::<TreeNodeJitAllocation>(this)),
            ) || {
                let object = Self::value_comp_mut(this) as *const MapValueCompareJitAllocationUsize;
                let a = __tree_const_iterator::deref::<pair<usize, JitAllocation>>(__tree_const_iterator::dec(
                    &raw mut prior,
                ));
                (*object).call_value(a, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(prior.__ptr)).base.__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_2(this, __v);
        }
        if (*Self::value_comp_mut(this))
            .call_value(__tree_const_iterator::deref::<pair<usize, JitAllocation>>(&raw const __hint), *__v)
        {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(Self::end_mut::<TreeNodeJitAllocation>(this)),
            ) || (*Self::value_comp_mut(this))
                .call_value_value(*__v, __tree_const_iterator::deref::<pair<usize, JitAllocation>>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<_, TreeNodeJitAllocation>(__hint.__ptr)).base.__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_2(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }

    pub unsafe fn __construct_node(
        this: *mut Self,
        __args: *const usize,
        __args_2: *mut JitAllocation,
    ) -> unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>> {
        let na = Self::__node_alloc_mut::<StlAllocator<TreeNodeJitAllocation>>(this);
        let mut h = <unique_ptr_2<TreeNodeJitAllocation, __tree_node_destructor<StlAllocator<TreeNodeJitAllocation>>>>::with_ptr_move(allocator_traits::allocate::<TreeNodeJitAllocation>(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<_, *const usize, *mut JitAllocation, _, _, _, StlAllocator<TreeNodeJitAllocation>>(
            unique_ptr_2::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeTree {
    #[inline]
    pub unsafe fn __insert_range_unique(
        this: *mut Self,
        mut __first: __map_iterator<TreeIteratorTree>,
        __last: __map_iterator<TreeIteratorTree>,
    ) {
        if eq(__first, __last) {
            return;
        }
        if Self::__root::<TreeNodeTree>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                    &mut rt::scoped(Self::__construct_node_5(this, __map_iterator::deref(&raw const __first))).0,
                )),
            );
            __map_iterator::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<_, TreeNodeTree>(__tree_max(__static_fancy_pointer_cast::<
            _,
            __tree_node_base,
        >(Self::__root::<
            TreeNodeTree,
        >(this))));
        while ne(__first, __last) {
            __try_key_extraction_closure_3::<ConstVector<u32>, _, _>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const ConstVector<u32>, __val: *mut pair<ConstVector<u32>, *mut Tree>| {
                        if (*Self::value_comp_mut(this)).call_value(TreeNodeTree::__get_value(*max_node), *__key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, nd = Self::__construct_node_5(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                                ConstVector<u32>,
                                LazySynthThreeWayComparatorU32Vector,
                                CharacterClassStringLess,
                                ConstVector<u32>,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, nd = Self::__construct_node_5(this, __val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *mut pair<ConstVector<u32>, *mut Tree>| {
                        rt::scoped!(unique_ptr_2<TreeNodeTree, __tree_node_destructor<ZoneAllocator<TreeNodeTree>>>, nd = Self::__construct_node_5(this, __val));
                        if (*Self::value_comp_mut(this)).call(
                            TreeNodeTree::__get_value(*max_node),
                            TreeNodeTree::__get_value(unique_ptr_2::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                                pair<ConstVector<u32>, *mut Tree>,
                                LazySynthThreeWayComparatorTree,
                                CharacterClassStringLess,
                                ConstVector<u32>,
                            >(
                                this,
                                TreeNodeTree::__get_value(unique_ptr_2::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                __map_iterator::deref(&raw const __first),
            );
            __map_iterator::inc(&raw mut __first);
        }
    }
}

impl TreeAssessment {
    #[inline]
    pub unsafe fn __insert_range_unique(
        this: *mut Self,
        mut __first: MapConstIteratorAssessment,
        __last: MapConstIteratorAssessment,
    ) {
        if map::eq_tree_const_iterator(__first, __last) {
            return;
        }
        if Self::__root::<TreeNodeAssessment>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                    &mut rt::scoped(Self::__construct_node::<_, TreeNodeAssessment>(
                        this,
                        MapConstIteratorAssessment::deref(&raw const __first),
                    ))
                    .0,
                )),
            );
            MapConstIteratorAssessment::inc(&raw mut __first);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, TreeNodeAssessment>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(Self::__root::<
                TreeNodeAssessment,
            >(this))));
        while ne_tree_const_iterator(__first, __last) {
            __try_key_extraction_closure_3::<InstructionOperand, _, _>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const InstructionOperand, __val: *const pair<InstructionOperand, *mut Assessment>| {
                        if (*Self::value_comp_mut(this)).call_value(TreeNodeAssessment::__get_value(*max_node), __key) {
                            // __key > __max_node
                            rt::scoped!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>, nd = Self::__construct_node::<_, TreeNodeAssessment>(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                                InstructionOperand,
                                LazySynthThreeWayComparatorAssessment,
                                OperandAsKeyLess,
                                InstructionOperand,
                            >(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>, nd = Self::__construct_node::<_, TreeNodeAssessment>(this, __val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *const pair<InstructionOperand, *mut Assessment>| {
                        rt::scoped!(unique_ptr_2<TreeNodeAssessment, __tree_node_destructor<ZoneAllocator<TreeNodeAssessment>>>, nd = Self::__construct_node::<_, TreeNodeAssessment>(this, __val));
                        if (*Self::value_comp_mut(this)).call(
                            TreeNodeAssessment::__get_value(*max_node),
                            TreeNodeAssessment::__get_value(unique_ptr_2::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const nd)),
                            );
                            *max_node = unique_ptr_2::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_2::<
                                pair<InstructionOperand, *mut Assessment>,
                                LazySynthThreeWayComparatorAssessmentPair,
                                OperandAsKeyLess,
                                InstructionOperand,
                            >(
                                this,
                                TreeNodeAssessment::__get_value(unique_ptr_2::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(
                                        &raw mut nd,
                                    )),
                                );
                            }
                        }
                    }
                },
                MapConstIteratorAssessment::deref(&raw const __first),
            );
            MapConstIteratorAssessment::inc(&raw mut __first);
        }
    }
}

impl TreeI8CharTraitsString {
    #[inline]
    pub unsafe fn __insert_range_unique_string_ptr_2(
        this: *mut Self,
        mut __first: *const string,
        __last: *const string,
    ) {
        if __first == __last {
            return;
        }
        if Self::__root::<__tree_node<string, string>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node_mut(this),
                &raw mut (*Self::__end_node_mut(this)).__left,
                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::release(
                    &mut rt::scoped(Self::__construct_node_5(this, __first)).0,
                )),
            );
            __first = __first.add(1);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<_, __tree_node<string, string>>(__tree_max(__static_fancy_pointer_cast::<
                _,
                __tree_node_base,
            >(Self::__root::<
                __tree_node<string, string>,
            >(
                this
            ))));
        while __first != __last {
            __try_key_extraction_closure_3::<string, _, *const string>(
                {
                    let max_node = &raw mut max_node;
                    move |__key: *const string, __val: *const string| {
                        if (*Self::value_comp_mut(this)).call_string_2(__tree_node::__get_value(*max_node), __key) {
                            // __key > __max_node
                            rt::scoped!(UniquePtrStringTreeNode, nd = Self::__construct_node_5(this, __val));
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrStringTreeNode::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_string(this, __key);
                            if (*__child).is_null() {
                                rt::scoped!(UniquePtrStringTreeNode, nd = Self::__construct_node_5(this, __val));
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrStringTreeNode::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                {
                    let max_node = &raw mut max_node;
                    move |__val: *const string| {
                        rt::scoped!(UniquePtrStringTreeNode, nd = Self::__construct_node_5(this, __val));
                        if (*Self::value_comp_mut(this)).call_string_2(
                            __tree_node::__get_value(*max_node),
                            __tree_node::__get_value(UniquePtrStringTreeNode::arrow(&raw const nd)),
                        ) {
                            // __node > __max_node
                            Self::__insert_node_at(
                                this,
                                __static_fancy_pointer_cast::<_, __tree_end_node>(*max_node),
                                &raw mut (**max_node).base.__right,
                                __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrStringTreeNode::get(
                                    &raw const nd,
                                )),
                            );
                            *max_node = UniquePtrStringTreeNode::release(&raw mut nd);
                        } else {
                            let pair { first: __parent, second: __child } = Self::__find_equal_mut_string(
                                this,
                                __tree_node::__get_value(UniquePtrStringTreeNode::arrow(&raw const nd)),
                            );
                            if (*__child).is_null() {
                                Self::__insert_node_at(
                                    this,
                                    __parent,
                                    __child,
                                    __static_fancy_pointer_cast::<_, __tree_node_base>(
                                        UniquePtrStringTreeNode::release(&raw mut nd),
                                    ),
                                );
                            }
                        }
                    }
                },
                __first,
            );
            __first = __first.add(1);
        }
    }

    pub unsafe fn __find_equal_mut_str(
        this: *mut Self,
        __v: *const *const i8,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<string, string>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, *const i8, string>::call::<
                _,
                *const string,
                __default_three_way_comparator_2<*const i8, string>,
            >(*__v, __tree_node::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }

    pub unsafe fn __count_unique_string_basic_string(this: *const Self, __k: *const string) -> usize {
        let mut rt_ = Self::__root::<__tree_node<string, string>>(this);
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<string>, string, string>::call::<
                _,
                *const string,
                __default_three_way_comparator_2<string, string>,
            >(__k, __tree_node::__get_value(rt_));
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string, string>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32I32ZoneAllocator {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_no_lower_bound(
        this: *const Self,
        __v: *const i32,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeI32I32ValueType>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorI32I32I32::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorI32I32I32::call(
                &raw const comp,
                *__v,
                *TreeNodeI32I32ValueType::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ =
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*rt_).__right);
            } else {
                return if !(*rt_).__right.is_null() {
                    __static_fancy_pointer_cast::<_, __tree_end_node>(__tree_min((*rt_).__right))
                } else {
                    result
                };
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_lower_bound(
        this: *const Self,
        __v: *const i32,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeI32I32ValueType>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorI32I32I32::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorI32I32I32::call(
                &raw const comp,
                *__v,
                *TreeNodeI32I32ValueType::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ =
                    __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeI32I32ValueType>((*rt_).__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_mut(
        this: *mut Self,
        __v: *const i32,
    ) -> __tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType> {
        __tree_iterator::with_void(Self::__lower_upper_bound_unique_impl_lower_bound(this, __v))
    }

    #[inline]
    pub unsafe fn __lower_bound_unique(
        this: *const Self,
        __v: *const i32,
    ) -> __tree_const_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType> {
        __tree_const_iterator::with_void(Self::__lower_upper_bound_unique_impl_lower_bound(this, __v))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_mut(
        this: *mut Self,
        __v: *const i32,
    ) -> __tree_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType> {
        __tree_iterator::with_void(Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique(
        this: *const Self,
        __v: *const i32,
    ) -> __tree_const_iterator<__value_type<i32, i32>, *mut TreeNodeI32I32ValueType> {
        __tree_const_iterator::from___tree_iterator(__tree_iterator::<
            __value_type<i32, i32>,
            *mut TreeNodeI32I32ValueType,
        >::with_void(
            Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v)
        ))
    }

    pub unsafe fn __construct_node_i32(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_1_2<*mut i32>,
    ) -> unique_ptr_2<TreeNodeI32I32ValueType, __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>> {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            TreeNodeI32I32ValueType,
            __tree_node_destructor<ZoneAllocator<TreeNodeI32I32ValueType>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<TreeNodeI32I32ValueType>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_tuple_i32::<_, _, _, ZoneAllocator<TreeNodeI32I32ValueType>, _, _>(
            unique_ptr_2::deref(&raw const h),
            na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeUsizeUsizeValueType {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize_value_type(
        this: *const Self,
        __v: *const usize,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeUsizeUsize>(this);
        let mut result = Self::__end_node(this);
        let comp = LazySynthThreeWayComparatorUsizeUsizeUsize::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorUsizeUsizeUsize::call(
                &raw const comp,
                *__v,
                *TreeNodeUsizeUsize::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeUsize>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeUsize>((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_usize(
        this: *const Self,
        __v: *const usize,
    ) -> __tree_const_iterator<__value_type<usize, usize>, *mut TreeNodeUsizeUsize> {
        __tree_const_iterator::with_void(Self::__lower_upper_bound_unique_impl_usize_value_type(this, __v))
    }
}

impl TreeU32U32Pair {
    #[inline]
    pub unsafe fn __upper_bound_unique_u32(
        this: *const Self,
        __v: *const u32,
    ) -> __tree_const_iterator<__value_type<u32, u32>, *mut TreeNodeU32U32> {
        __tree_const_iterator::from___tree_iterator(
            __tree_iterator::<__value_type<u32, u32>, *mut TreeNodeU32U32>::with_void(
                Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v),
            ),
        )
    }
}

impl TreeCodeEntryMapInfo {
    #[inline]
    pub unsafe fn __upper_bound_multi(
        this: *mut Self,
        __v: *const usize,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo> {
        Self::__upper_bound_multi_with_root(
            this,
            __v,
            Self::__root::<TreeNodeCodeEntryMapInfo>(this),
            Self::__end_node_mut(this),
        )
    }

    pub unsafe fn __lower_bound_multi(
        this: *mut Self,
        __v: *const usize,
        mut __root: *mut TreeNodeCodeEntryMapInfo,
        mut __result: *mut __tree_end_node,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo> {
        while !__root.is_null() {
            if !(*Self::value_comp_mut(this)).call_value(TreeNodeCodeEntryMapInfo::__get_value(__root), *__v) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi_with_root(
        this: *mut Self,
        __v: *const usize,
        mut __root: *mut TreeNodeCodeEntryMapInfo,
        mut __result: *mut __tree_end_node,
    ) -> __tree_iterator<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo> {
        while !__root.is_null() {
            if (*Self::value_comp_mut(this)).call_value_value(*__v, TreeNodeCodeEntryMapInfo::__get_value(__root)) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_iterator::with_void(__result)
    }

    pub unsafe fn __equal_range_multi(this: *mut Self, __k: *const usize) -> PairUsizeValueTypeUsizeValueType {
        let mut result = Self::__end_node_mut(this);
        let mut rt_ = Self::__root::<TreeNodeCodeEntryMapInfo>(this);
        let comp = LazySynthThreeWayComparatorCodeEntryMapInfo::new(Self::value_comp_mut(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorCodeEntryMapInfo::call_2(
                &raw const comp,
                *__k,
                TreeNodeCodeEntryMapInfo::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ =
                    __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return PairUsizeValueTypeUsizeValueType::with_u1(
                    Self::__lower_bound_multi(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_with_root(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, TreeNodeCodeEntryMapInfo>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                );
            }
        }
        PairUsizeValueTypeUsizeValueType::with_u1(
            __tree_iterator::<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>::with_void(result),
            __tree_iterator::<__value_type<usize, CodeEntryMapInfo>, *mut TreeNodeCodeEntryMapInfo>::with_void(result),
        )
    }
}

impl TreeU16 {
    #[inline]
    pub unsafe fn __construct_from_tree_u16(
        this: *mut Self,
        __src: *mut __tree_node_2<u16>,
        __construct: impl Fn(u16) -> UniquePtrU16Allocator + Copy,
    ) -> *mut __tree_node_2<u16> {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(UniquePtrU16Allocator, new_node = __construct(*__tree_node_2::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>,
            left = <unique_ptr_2<__tree_node_2<u16>, TreeDeleterU16>>::with_ptr_move(
                Self::__construct_from_tree_u16(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node_2<u16>>((*(__src as *mut __tree_end_node)).__left),
                    __construct
                ),
                TreeDeleterU16::new(&raw mut (*this).__begin_node as *mut allocator<__tree_node_2<u16>>)
            )
        );
        let right = Self::__construct_from_tree_u16(
            this,
            __static_fancy_pointer_cast::<_, __tree_node_2<u16>>((*__src).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrU16Allocator::release(&raw mut new_node);
        (*new_node_ptr).__is_black = (*__src).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*new_node_ptr).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*new_node_ptr).__right.is_null() {
            (*(*new_node_ptr).__right).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeBlock {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut __tree_node<*const Block, *const Block>,
        __construct: impl Fn(*const *const Block) -> UniquePtrBlockTreeNode + Copy,
    ) -> *mut __tree_node<*const Block, *const Block> {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(UniquePtrBlockTreeNode, new_node = __construct(__tree_node::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node<*const Block, *const Block>, TreeDeleterBlockCmp>,
            left = <unique_ptr_2<__tree_node<*const Block, *const Block>, TreeDeleterBlockCmp>>::with_ptr_move(
                Self::__construct_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node<*const Block, *const Block>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeDeleterBlockCmp::new(&raw mut (*this).__node_alloc)
            )
        );
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<*const Block, *const Block>>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr = UniquePtrBlockTreeNode::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeStringConst {
    #[inline]
    pub unsafe fn __construct_from_tree_string_map_value_compare(
        this: *mut Self,
        __src: *mut TreeNodeStringConst,
        __construct: impl Fn(
            *const pair<string, string>,
        )
            -> unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>
        + Copy,
    ) -> *mut TreeNodeStringConst {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>, new_node = __construct(TreeNodeStringConst::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst>, left = <unique_ptr_2<TreeNodeStringConst, TreeDeleterStringConst>>::with_ptr_move(Self::__construct_from_tree_string_map_value_compare(this, __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterStringConst::new(&raw mut (*this).__begin_node as *mut allocator<TreeNodeStringConst>)));
        let right = Self::__construct_from_tree_string_map_value_compare(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeStringConst>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    pub unsafe fn __construct_node_string_value_type_string_const(
        this: *mut Self,
        __args: *mut pair<*const i8, *const i8>,
    ) -> unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeStringConst>>(this);
        let mut h =
            <unique_ptr_2<TreeNodeStringConst, __tree_node_destructor<allocator<TreeNodeStringConst>>>>::with_ptr_move(
                allocator_traits::allocate::<TreeNodeStringConst>(na, 1),
                __tree_node_destructor::new(na, false),
            );
        let _h = rt::guard(&raw mut h);
        __construct_at_str_pair(unique_ptr_2::deref(&raw const h), *na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeNodePersistentMapI32 {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeNodePersistentMapI32,
        __construct: impl Fn(
            *const pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        ) -> unique_ptr_2<
            TreeNodeNodePersistentMapI32,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>,
        > + Copy,
    ) -> *mut TreeNodeNodePersistentMapI32 {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeNodePersistentMapI32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapI32>>>, new_node = __construct(TreeNodeNodePersistentMapI32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32>, left = <unique_ptr_2<TreeNodeNodePersistentMapI32, TreeDeleterNodePersistentMapI32>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterNodePersistentMapI32::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeNodePersistentMapI32,
        __src: *mut TreeNodeNodePersistentMapI32,
        __assign: impl Fn(
            *mut pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
            *const pair<i32, PersistentMap<*mut Node, FieldOrElementValue>>,
        ) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeNodePersistentMapI32) -> *mut TreeNodeNodePersistentMapI32 + Copy,
    ) -> *mut TreeNodeNodePersistentMapI32 {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeNodePersistentMapI32::__get_value(__dest), TreeNodeNodePersistentMapI32::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeNodePersistentMapI32 =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeNodePersistentMapI32 =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapI32>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeBranchCondition {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeBranchCondition,
        __construct: impl Fn(
            *const pair<pair<*mut Node, usize>, BranchCondition>,
        ) -> unique_ptr_2<
            TreeNodeBranchCondition,
            __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>,
        > + Copy,
    ) -> *mut TreeNodeBranchCondition {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeBranchCondition, __tree_node_destructor<ZoneAllocator<TreeNodeBranchCondition>>>, new_node = __construct(TreeNodeBranchCondition::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition>, left = <unique_ptr_2<TreeNodeBranchCondition, TreeDeleterBranchCondition>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeBranchCondition>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterBranchCondition::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeBranchCondition>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeBranchCondition,
        __src: *mut TreeNodeBranchCondition,
        __assign: impl Fn(
            *mut pair<pair<*mut Node, usize>, BranchCondition>,
            *const pair<pair<*mut Node, usize>, BranchCondition>,
        ) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeBranchCondition) -> *mut TreeNodeBranchCondition + Copy,
    ) -> *mut TreeNodeBranchCondition {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeBranchCondition::__get_value(__dest), TreeNodeBranchCondition::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeBranchCondition>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeBranchCondition>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeBranchCondition =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeBranchCondition>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeBranchCondition>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeBranchCondition>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeBranchCondition =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeBranchCondition>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeNodeWithType {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeNodeWithType,
        __construct: impl Fn(
            *const pair<pair<*mut Node, usize>, NodeWithType>,
        ) -> unique_ptr_2<
            TreeNodeNodeWithType,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>,
        > + Copy,
    ) -> *mut TreeNodeNodeWithType {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeNodeWithType, __tree_node_destructor<ZoneAllocator<TreeNodeNodeWithType>>>, new_node = __construct(TreeNodeNodeWithType::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType>, left = <unique_ptr_2<TreeNodeNodeWithType, TreeDeleterNodeWithType>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeNodeWithType>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterNodeWithType::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeNodeWithType>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeNodeWithType,
        __src: *mut TreeNodeNodeWithType,
        __assign: impl Fn(
            *mut pair<pair<*mut Node, usize>, NodeWithType>,
            *const pair<pair<*mut Node, usize>, NodeWithType>,
        ) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeNodeWithType) -> *mut TreeNodeNodeWithType + Copy,
    ) -> *mut TreeNodeNodeWithType {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeNodeWithType::__get_value(__dest), TreeNodeNodeWithType::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodeWithType>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeNodeWithType>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeNodeWithType =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodeWithType>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodeWithType>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodeWithType>((*(__src as *mut __tree_node_base)).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeNodeWithType =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodeWithType>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeNodePersistentMapU32 {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeNodePersistentMapU32,
        __construct: impl Fn(
            *const pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        ) -> unique_ptr_2<
            TreeNodeNodePersistentMapU32,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>,
        > + Copy,
    ) -> *mut TreeNodeNodePersistentMapU32 {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeNodePersistentMapU32, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapU32>>>, new_node = __construct(TreeNodeNodePersistentMapU32::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32>, left = <unique_ptr_2<TreeNodeNodePersistentMapU32, TreeDeleterNodePersistentMapU32>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterNodePersistentMapU32::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeNodePersistentMapU32,
        __src: *mut TreeNodeNodePersistentMapU32,
        __assign: impl Fn(
            *mut pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            *const pair<u32, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        ) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeNodePersistentMapU32) -> *mut TreeNodeNodePersistentMapU32 + Copy,
    ) -> *mut TreeNodeNodePersistentMapU32 {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeNodePersistentMapU32::__get_value(__dest), TreeNodeNodePersistentMapU32::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeNodePersistentMapU32 =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeNodePersistentMapU32 =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapU32>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeMapRefZoneCompactSet {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeMapRefZoneCompactSet,
        __construct: impl Fn(
            *const pair<*mut Node, ZoneCompactSet<MapRef>>,
        ) -> unique_ptr_2<
            TreeNodeMapRefZoneCompactSet,
            __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>,
        > + Copy,
    ) -> *mut TreeNodeMapRefZoneCompactSet {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeMapRefZoneCompactSet, __tree_node_destructor<ZoneAllocator<TreeNodeMapRefZoneCompactSet>>>, new_node = __construct(TreeNodeMapRefZoneCompactSet::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet>, left = <unique_ptr_2<TreeNodeMapRefZoneCompactSet, TreeDeleterMapRefZoneCompactSet>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeMapRefZoneCompactSet>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterMapRefZoneCompactSet::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeMapRefZoneCompactSet>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeFieldInfo {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeFieldInfo,
        __construct: impl Fn(
            *const pair<*mut Node, CsaLoadEliminationFieldInfo>,
        )
            -> unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>>
        + Copy,
    ) -> *mut TreeNodeFieldInfo {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo>>>, new_node = __construct(TreeNodeFieldInfo::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo>, left = <unique_ptr_2<TreeNodeFieldInfo, TreeDeleterFieldInfo>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeFieldInfo>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterFieldInfo::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeFieldInfo>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeFieldInfo,
        __src: *mut TreeNodeFieldInfo,
        __assign: impl Fn(
            *mut pair<*mut Node, CsaLoadEliminationFieldInfo>,
            *const pair<*mut Node, CsaLoadEliminationFieldInfo>,
        ) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeFieldInfo) -> *mut TreeNodeFieldInfo + Copy,
    ) -> *mut TreeNodeFieldInfo {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeFieldInfo::__get_value(__dest), TreeNodeFieldInfo::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeFieldInfo>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeFieldInfo>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeFieldInfo =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeFieldInfo>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeFieldInfo>((*(__dest as *mut __tree_node_base)).__right),
                    __static_fancy_pointer_cast::<_, TreeNodeFieldInfo>((*(__src as *mut __tree_node_base)).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeFieldInfo =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeFieldInfo>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeFieldInfo_2 {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeFieldInfo_2,
        __construct: impl Fn(
            *const pair<*mut Node, LoadEliminationFieldInfo>,
        ) -> unique_ptr_2<
            TreeNodeFieldInfo_2,
            __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>,
        > + Copy,
    ) -> *mut TreeNodeFieldInfo_2 {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeFieldInfo_2, __tree_node_destructor<ZoneAllocator<TreeNodeFieldInfo_2>>>, new_node = __construct(TreeNodeFieldInfo_2::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2>, left = <unique_ptr_2<TreeNodeFieldInfo_2, TreeDeleterFieldInfo_2>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeFieldInfo_2>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterFieldInfo_2::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeFieldInfo_2>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeNodePersistentMapNodeFieldInfo {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeNodePersistentMapNodeFieldInfo,
        __construct: impl Fn(
            *const pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        ) -> unique_ptr_2<
            TreeNodeNodePersistentMapNodeFieldInfo,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>>,
        > + Copy,
    ) -> *mut TreeNodeNodePersistentMapNodeFieldInfo {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, __tree_node_destructor<ZoneAllocator<TreeNodeNodePersistentMapNodeFieldInfo>>>, new_node = __construct(TreeNodeNodePersistentMapNodeFieldInfo::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode>, left = <unique_ptr_2<TreeNodeNodePersistentMapNodeFieldInfo, TreeDeleterNodePersistentMapNode>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterNodePersistentMapNode::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeNodePersistentMapNodeFieldInfo,
        __src: *mut TreeNodeNodePersistentMapNodeFieldInfo,
        __assign: impl Fn(
            *mut pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
            *const pair<*mut Node, PersistentMap<*mut Node, CsaLoadEliminationFieldInfo>>,
        ) + Copy,
        __construct_subtree: impl Fn(
            *mut TreeNodeNodePersistentMapNodeFieldInfo,
        ) -> *mut TreeNodeNodePersistentMapNodeFieldInfo
        + Copy,
    ) -> *mut TreeNodeNodePersistentMapNodeFieldInfo {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(
            TreeNodeNodePersistentMapNodeFieldInfo::__get_value(__dest),
            TreeNodeNodePersistentMapNodeFieldInfo::__get_value(__src),
        );
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeNodePersistentMapNodeFieldInfo =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeNodePersistentMapNodeFieldInfo =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodePersistentMapNodeFieldInfo>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeFieldOrElementValue {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeFieldOrElementValue,
        __construct: impl Fn(
            *const pair<*mut Node, FieldOrElementValue>,
        ) -> unique_ptr_2<
            TreeNodeFieldOrElementValue,
            __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>,
        > + Copy,
    ) -> *mut TreeNodeFieldOrElementValue {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeFieldOrElementValue, __tree_node_destructor<ZoneAllocator<TreeNodeFieldOrElementValue>>>, new_node = __construct(TreeNodeFieldOrElementValue::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue>, left = <unique_ptr_2<TreeNodeFieldOrElementValue, TreeDeleterFieldOrElementValue>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterFieldOrElementValue::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeFieldOrElementValue,
        __src: *mut TreeNodeFieldOrElementValue,
        __assign: impl Fn(*mut pair<*mut Node, FieldOrElementValue>, *const pair<*mut Node, FieldOrElementValue>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeFieldOrElementValue) -> *mut TreeNodeFieldOrElementValue + Copy,
    ) -> *mut TreeNodeFieldOrElementValue {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeFieldOrElementValue::__get_value(__dest), TreeNodeFieldOrElementValue::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>(
                        (*(__dest as *mut __tree_end_node)).__left,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>(
                        (*(__src as *mut __tree_end_node)).__left,
                    ),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeFieldOrElementValue =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>(
                        (*(__src as *mut __tree_node_base)).__right,
                    ),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeFieldOrElementValue =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeFieldOrElementValue>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeNodeVariable {
    #[inline]
    pub unsafe fn __construct_from_tree(
        this: *mut Self,
        __src: *mut TreeNodeNodeVariable,
        __construct: impl Fn(
            *const pair<Variable, *mut Node>,
        ) -> unique_ptr_2<
            TreeNodeNodeVariable,
            __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>,
        > + Copy,
    ) -> *mut TreeNodeNodeVariable {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(unique_ptr_2<TreeNodeNodeVariable, __tree_node_destructor<ZoneAllocator<TreeNodeNodeVariable>>>, new_node = __construct(TreeNodeNodeVariable::__get_value(__src)));
        rt::scoped!(unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable>, left = <unique_ptr_2<TreeNodeNodeVariable, TreeDeleterNodeVariable>>::with_ptr_move(Self::__construct_from_tree(this, __static_fancy_pointer_cast::<_, TreeNodeNodeVariable>((*(__src as *mut __tree_end_node)).__left), __construct), TreeDeleterNodeVariable::new(&raw mut (*this).__node_alloc)));
        let right = Self::__construct_from_tree(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeNodeVariable>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = unique_ptr_2::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __assign_from_tree(
        this: *mut Self,
        __dest: *mut TreeNodeNodeVariable,
        __src: *mut TreeNodeNodeVariable,
        __assign: impl Fn(*mut pair<Variable, *mut Node>, *const pair<Variable, *mut Node>) + Copy,
        __construct_subtree: impl Fn(*mut TreeNodeNodeVariable) -> *mut TreeNodeNodeVariable + Copy,
    ) -> *mut TreeNodeNodeVariable {
        if __src.is_null() {
            Self::destroy_with_nd(this, __dest);
            return ptr::null_mut();
        }
        __assign(TreeNodeNodeVariable::__get_value(__dest), TreeNodeNodeVariable::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodeVariable>((*(__dest as *mut __tree_end_node)).__left),
                    __static_fancy_pointer_cast::<_, TreeNodeNodeVariable>((*(__src as *mut __tree_end_node)).__left),
                    __assign,
                    __construct_subtree,
                ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left: *mut TreeNodeNodeVariable =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodeVariable>(
                    (*(__src as *mut __tree_end_node)).__left,
                ));
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<_, __tree_node_base>(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(Self::__assign_from_tree(
                    this,
                    __static_fancy_pointer_cast::<_, TreeNodeNodeVariable>(
                        (*(__dest as *mut __tree_node_base)).__right,
                    ),
                    __static_fancy_pointer_cast::<_, TreeNodeNodeVariable>((*(__src as *mut __tree_node_base)).__right),
                    __assign,
                    __construct_subtree,
                ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right: *mut TreeNodeNodeVariable =
                __construct_subtree(__static_fancy_pointer_cast::<_, TreeNodeNodeVariable>(
                    (*(__src as *mut __tree_node_base)).__right,
                ));
            (*(__dest as *mut __tree_node_base)).__right =
                __static_fancy_pointer_cast::<_, __tree_node_base>(new_right);
            (*(new_right as *mut __tree_node_base)).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(__dest);
        }
        __dest
    }
}

impl TreeUsizeUsize {
    #[inline]
    pub unsafe fn __construct_from_tree_usize(
        this: *mut Self,
        __src: *mut __tree_node<usize, usize>,
        __construct: impl Fn(usize) -> UniquePtrUsizeTreeNodeAllocator + Copy,
    ) -> *mut __tree_node<usize, usize> {
        if __src.is_null() {
            return ptr::null_mut();
        }
        rt::scoped!(UniquePtrUsizeTreeNodeAllocator, new_node = __construct(*__tree_node::__get_value(__src)));
        rt::scoped!(
            unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>,
            left = <unique_ptr_2<__tree_node<usize, usize>, TreeDeleterUsizeUsizeAllocator>>::with_ptr_move(
                Self::__construct_from_tree_usize(
                    this,
                    __static_fancy_pointer_cast::<_, __tree_node<usize, usize>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeDeleterUsizeUsizeAllocator::new(
                    &raw mut (*this).__begin_node as *mut allocator<__tree_node<usize, usize>>
                )
            )
        );
        let right = Self::__construct_from_tree_usize(
            this,
            __static_fancy_pointer_cast::<_, __tree_node<usize, usize>>((*(__src as *mut __tree_node_base)).__right),
            __construct,
        );
        let new_node_ptr = UniquePtrUsizeTreeNodeAllocator::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::release(&raw mut left));
        (*(new_node_ptr as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<_, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<_, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }
}

impl TreeU32PairCallTargetVector {
    pub unsafe fn __move_assign_u32(this: *mut Self, __t: *mut Self, p2: false_type) {
        Self::destroy_with_nd_value_type_3(
            this,
            __static_fancy_pointer_cast::<_, TreeNodeU32PairCallTargetVector>((*Self::__end_node_mut(this)).__left),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareU32PairU32CallTargetVector::assign_move(
            &raw mut (*this).__begin_node as *mut MapValueCompareU32PairU32CallTargetVector,
            &raw mut (*__t).__begin_node as *mut MapValueCompareU32PairU32CallTargetVector,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent =
                __static_fancy_pointer_cast_2(Self::__end_node_mut(this));
            (*__t).__begin_node = Self::__end_node_mut(__t);
            (*Self::__end_node_mut(__t)).__left = ptr::null_mut();
            (*__t).__size = 0;
        }
    }
}

impl TreeSegmentedTableSegment_2 {
    pub unsafe fn swap(this: *mut Self, __t: *mut Self) {
        swap_mut(&raw mut (*this).__begin_node, &raw mut (*__t).__begin_node);
        swap_mut(&raw mut (*this).__end_node, &raw mut (*__t).__end_node);
        swap_mut(&raw mut (*this).__size, &raw mut (*__t).__size);
        swap_mut_5(
            &raw mut (*this).__begin_node as *mut less<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
            &raw mut (*__t).__begin_node as *mut less<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node_mut(this);
        } else {
            (*(*Self::__end_node_mut(this)).__left).__parent = Self::__end_node_mut(this);
        }
        if (*__t).__size == 0 {
            (*__t).__begin_node = Self::__end_node_mut(__t);
        } else {
            (*(*Self::__end_node_mut(__t)).__left).__parent = Self::__end_node_mut(__t);
        }
    }
}

impl TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<TreeNodeSourceTextModuleDescriptorEntry_2>(this);
        if !nd.is_null() {
            loop {
                if MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call(
                    Self::value_comp_mut(this),
                    *__v,
                    *TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(nd),
                ) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<_, TreeNodeSourceTextModuleDescriptorEntry_2>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node_mut(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptorEntry,
    ) -> __tree_iterator<
        __value_type<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
        *mut TreeNodeSourceTextModuleDescriptorEntry_2,
    > {
        rt::scoped!(unique_ptr_2<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_node_destructor<ZoneAllocator<TreeNodeSourceTextModuleDescriptorEntry_2>>>, h = Self::__construct_node_2::<*mut *const AstRawString, *mut *mut SourceTextModuleDescriptorEntry, _, _>(this, __args, __args_2));
        let mut parent = ptr::null_mut::<__tree_end_node>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(unique_ptr_2::arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<_, __tree_node_base>(unique_ptr_2::get(&raw const h)),
        );
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2(unique_ptr_2::release(&raw mut h)))
    }
}

impl TreeLiveRange {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const *mut LiveRange,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<__tree_node<*mut LiveRange, *mut LiveRange>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp_mut(this)).call(*__v, *__tree_node::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<_, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node_mut(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *const *mut LiveRange,
    ) -> __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        rt::scoped!(
            UniquePtrLiveRange,
            h = Self::__construct_node::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(this, __args)
        );
        let mut parent = ptr::null_mut::<__tree_end_node>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            __tree_node::__get_value(UniquePtrLiveRange::arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<_, __tree_node_base>(UniquePtrLiveRange::get(&raw const h)),
        );
        __tree_iterator::with___tree_node(__static_fancy_pointer_cast_2(UniquePtrLiveRange::release(&raw mut h)))
    }

    pub unsafe fn __erase_multi(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        let mut p = Self::__equal_range_multi(this, __k);
        let mut r: usize = 0;
        while tree::ne(p.first, p.second) {
            p.first = Self::erase(this, __tree_const_iterator::from___tree_iterator(p.first));
            r = r.wrapping_add(1);
        }
        r
    }

    pub unsafe fn __lower_bound_multi(
        this: *mut Self,
        __v: *const *mut LiveRange,
        mut __root: *mut __tree_node<*mut LiveRange, *mut LiveRange>,
        mut __result: *mut __tree_end_node,
    ) -> __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        while !__root.is_null() {
            if !(*Self::value_comp_mut(this)).call(*__tree_node::__get_value(__root), *__v) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_iterator::with_void(__result)
    }

    pub unsafe fn __upper_bound_multi(
        this: *mut Self,
        __v: *const *mut LiveRange,
        mut __root: *mut __tree_node<*mut LiveRange, *mut LiveRange>,
        mut __result: *mut __tree_end_node,
    ) -> __tree_iterator<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>> {
        while !__root.is_null() {
            if (*Self::value_comp_mut(this)).call(*__v, *__tree_node::__get_value(__root)) {
                __result = __static_fancy_pointer_cast::<_, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        __tree_iterator::with_void(__result)
    }

    pub unsafe fn __equal_range_multi(this: *mut Self, __k: *const *mut LiveRange) -> PairLiveRange {
        let mut result = Self::__end_node_mut(this);
        let mut rt_ = Self::__root::<__tree_node<*mut LiveRange, *mut LiveRange>>(this);
        let comp = __lazy_synth_three_way_comparator_2::<UnhandledLiveRangeOrdering, *mut LiveRange>::new(
            Self::value_comp_mut(this),
        );
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __k, __tree_node::__get_value(rt_));
            if __lazy_compare_result::<UnhandledLiveRangeOrdering, *mut LiveRange>::__less_2(&raw const comp_res) {
                result = __static_fancy_pointer_cast::<_, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<UnhandledLiveRangeOrdering, *mut LiveRange>::__greater_2(
                &raw const comp_res,
            ) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return PairLiveRange::with_u1(
                    Self::__lower_bound_multi(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<_, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<_, __tree_node<*mut LiveRange, *mut LiveRange>>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                );
            }
        }
        PairLiveRange::with_u1(
            __tree_iterator::<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>::with_void(result),
            __tree_iterator::<*mut LiveRange, *mut __tree_node<*mut LiveRange, *mut LiveRange>>::with_void(result),
        )
    }
}

impl TreeI32ValueNode {
    pub unsafe fn __find_equal_mut_value_node(
        this: *mut Self,
        __v: *const TupleValueNode,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<TupleValueNode, TupleValueNode>>(this);
        if nd.is_null() {
            let end = Self::__end_node_mut(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<LessVoid, TupleValueNode, TupleValueNode>::call_3::<
                *const TupleValueNode,
                _,
                _,
                _,
            >(__v, __tree_node::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<_, __tree_node<TupleValueNode, TupleValueNode>>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<_, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<_, __tree_node<TupleValueNode, TupleValueNode>>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<_, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl __tree<AddressRegion, StartAddressLess, allocator<AddressRegion>> {
    pub unsafe fn __find_equal_tree_const_iterator_address_region(
        this: *mut Self,
        __hint: __tree_const_iterator<AddressRegion, *mut __tree_node<AddressRegion, AddressRegion>>,
        __dummy: *mut *mut __tree_node_base,
        __v: *const AddressRegion,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if eq_tree_const_iterator(
            __hint,
            __tree_const_iterator::from___tree_iterator(Self::end_mut::<__tree_node<AddressRegion, AddressRegion>>(
                this,
            )),
        ) || (*Self::value_comp_mut(this))
            .call(*__v, *__tree_const_iterator::deref::<AddressRegion>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if eq_tree_const_iterator(
                prior,
                __tree_const_iterator::from___tree_iterator(
                    Self::begin_mut::<__tree_node<AddressRegion, AddressRegion>>(this),
                ),
            ) || {
                let object = Self::value_comp_mut(this) as *const StartAddressLess;
                let a = *__tree_const_iterator::deref::<AddressRegion>(__tree_const_iterator::dec(&raw mut prior));
                (*object).call(a, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<_, __tree_node<AddressRegion, AddressRegion>>(
                        prior.__ptr,
                    ))
                    .base
                    .__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_7::<
                AddressRegion,
                __lazy_synth_three_way_comparator_2<StartAddressLess, AddressRegion>,
                StartAddressLess,
                AddressRegion,
            >(this, __v);
        }
        if (*Self::value_comp_mut(this)).call(*__tree_const_iterator::deref::<AddressRegion>(&raw const __hint), *__v) {
            // check after
            // *__hint < __v
            let next = iterator::next(__hint, 1);
            if eq_tree_const_iterator(
                next,
                __tree_const_iterator::from___tree_iterator(
                    Self::end_mut::<__tree_node<AddressRegion, AddressRegion>>(this),
                ),
            ) || (*Self::value_comp_mut(this))
                .call(*__v, *__tree_const_iterator::deref::<AddressRegion>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*__tree_const_iterator::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<_, __tree_node<AddressRegion, AddressRegion>>(
                            __hint.__ptr,
                        ))
                        .base
                        .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_7::<
                AddressRegion,
                __lazy_synth_three_way_comparator_2<StartAddressLess, AddressRegion>,
                StartAddressLess,
                AddressRegion,
            >(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<_, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreePerContextData {
    pub unsafe fn __construct_node_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const i32>,
        __args_3: *mut tuple_0,
    ) -> unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodePerContextData>>(this);
        let mut h = <unique_ptr_2<TreeNodePerContextData, __tree_node_destructor<allocator<TreeNodePerContextData>>>>::with_ptr_move(allocator_traits::allocate::<TreeNodePerContextData>(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_i32_tuple(
            unique_ptr_2::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI32SlotKind {
    pub unsafe fn __construct_node_slot_kind(this: *mut Self, __args: *mut PairSlotKindConst) -> UniquePtrSlotKind {
        let na = Self::__node_alloc_mut(this);
        let mut h = UniquePtrSlotKind::with_ptr_move(
            allocator_traits::allocate::<__tree_node<ValueTypeI32, PairSlotKindConst>>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_slot_kind_ref(UniquePtrSlotKind::deref(&raw const h), na, __args);
        (*UniquePtrSlotKind::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeU8ValueType {
    pub unsafe fn __construct_node_i32(
        this: *mut Self,
        __args: u8,
        __args_2: i32,
    ) -> unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeU8>>(this);
        let mut h = <unique_ptr_2<TreeNodeU8, __tree_node_destructor<allocator<TreeNodeU8>>>>::with_ptr_move(
            allocator_traits::allocate::<TreeNodeU8>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_u8_ref(unique_ptr_2::deref(&raw const h), *na, __args, __args_2);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI8UniqueArray {
    pub unsafe fn __construct_node_u32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple_1<*const u32>,
        __args_3: *mut tuple_1_2<*mut usize>,
    ) -> unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>> {
        let na = Self::__node_alloc_mut::<allocator<TreeNodeI8UniqueArray>>(this);
        let mut h = <unique_ptr_2<TreeNodeI8UniqueArray, __tree_node_destructor<allocator<TreeNodeI8UniqueArray>>>>::with_ptr_move(allocator_traits::allocate::<TreeNodeI8UniqueArray>(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_u32(unique_ptr_2::deref(&raw const h), *na, *__args, *__args_2, *__args_3);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeComputeStateFromManyPredecessorsVote {
    pub unsafe fn __construct_node_top_level_live_range(
        this: *mut Self,
        __args: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) -> unique_ptr_2<
        TreeNodeComputeStateFromManyPredecessorsVote,
        __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
    > {
        let na = Self::__node_alloc_mut(this);
        let mut h = <unique_ptr_2<
            TreeNodeComputeStateFromManyPredecessorsVote,
            __tree_node_destructor<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>,
        >>::with_ptr_move(
            allocator_traits::allocate::<TreeNodeComputeStateFromManyPredecessorsVote>(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_top_level_live_range(unique_ptr_2::deref(&raw const h), na, __args);
        (*unique_ptr_2::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeDisassemblyCollectorImpl {
    pub unsafe fn erase_string16(
        this: *mut Self,
        __p: __tree_const_iterator<
            ValueTypeDisassemblyCollectorImpl,
            *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
        >,
    ) -> __tree_iterator<
        ValueTypeDisassemblyCollectorImpl,
        *mut __tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>,
    > {
        let np = __tree_const_iterator::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer(this, np);
        let na = Self::__node_alloc_mut::<
            allocator<__tree_node<ValueTypeDisassemblyCollectorImpl, PairString16ConstDisassemblyCollectorImpl>>,
        >(this);
        allocator_traits::destroy_pair_5(
            *na,
            __tree_const_iterator::deref::<PairString16ConstDisassemblyCollectorImpl>(&raw const __p)
                as *mut PairString16ConstDisassemblyCollectorImpl,
        );
        allocator_traits::deallocate(na, np, 1);
        r
    }
}

impl TreeI32ZoneIntAllocator {
    pub unsafe fn __count_unique(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root::<__tree_node_2<i32>>(this);
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<i32>, i32, i32>::call::<
                _,
                _,
                __default_three_way_comparator<i32>,
            >(*__k, *__tree_node_2::__get_value(rt_));
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>((*(rt_ as *mut __tree_end_node)).__left);
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeUsizeOpIndex {
    pub unsafe fn __count_unique(this: *const Self, __k: *const OpIndex) -> usize {
        let mut rt_ = Self::__root::<TreeNodeUsizeOpIndex>(this);
        let comp = LazySynthThreeWayComparatorUsizeOpIndexOpIndex::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorUsizeOpIndexOpIndex::call(
                &raw const comp,
                __k,
                TreeNodeUsizeOpIndex::__get_value(rt_),
            );
            if __lazy_compare_result::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeOpIndex>((*(rt_ as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, TreeNodeUsizeOpIndex>((*(rt_ as *mut __tree_node_base)).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI8CharTraitsStringView {
    pub unsafe fn __count_unique_string_view(this: *const Self, __k: *const string_view) -> usize {
        let mut rt_ = Self::__root::<__tree_node<string_view, string_view>>(this);
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<less<string_view>, string_view, string_view>::call_2(
                *__k,
                *__tree_node::__get_value(rt_),
            );
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string_view, string_view>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node<string_view, string_view>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32I32Allocator {
    pub unsafe fn __count_unique_builtin(this: *const Self, __k: *const Builtin) -> usize {
        let mut rt_ = Self::__root::<__tree_node_2<i32>>(this);
        let comp = __lazy_synth_three_way_comparator_2::<less<i32>, Builtin>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __k, __tree_node_2::__get_value(rt_));
            if __lazy_compare_result::<less<i32>, Builtin>::__less_builtin(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>((*(rt_ as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::<less<i32>, Builtin>::__greater_builtin(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<i32>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeOpIndexZoneAllocator {
    pub unsafe fn __count_unique(this: *const Self, __k: *const OpIndex) -> usize {
        let mut rt_ = Self::__root::<__tree_node_2<OpIndex>>(this);
        let comp = __lazy_synth_three_way_comparator_2::<less<OpIndex>, OpIndex>::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res =
                __lazy_synth_three_way_comparator_2::call(&raw const comp, __k, __tree_node_2::__get_value(rt_));
            if __lazy_compare_result::__less(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<OpIndex>>((*(rt_ as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::__greater(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<_, __tree_node_2<OpIndex>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}
