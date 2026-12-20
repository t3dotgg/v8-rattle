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

use crate::include::v8_isolate::Isolate;
use crate::lib::{iterator, tree};
use crate::lib::compare::strong_ordering;
use crate::lib::functional::{LessSegmentedTableSegment_2, LessVoid, less};
use crate::lib::map::{
    LazySynthThreeWayComparatorAssessment, LazySynthThreeWayComparatorCodeEntryMapInfo,
    LazySynthThreeWayComparatorI32I32I32, LazySynthThreeWayComparatorI32SlotKind,
    LazySynthThreeWayComparatorJitAllocationUsize, LazySynthThreeWayComparatorNodePtrCodeAssemblerVariableImpl,
    LazySynthThreeWayComparatorPair, LazySynthThreeWayComparatorU32VectorConst,
    LazySynthThreeWayComparatorUsizeOpIndexOpIndex, LazySynthThreeWayComparatorUsizeUsizeMapValueCompareUsize,
    MapValueCompareI8CharTraitsMeasureUnit, MapValueCompareJitAllocationUsize,
    MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2,
    MapValueCompareU32PairVectorU32CallTargetVector, MapValueCompareU32VectorConst, __map_const_iterator,
    __map_iterator, eq, eq_tree_const_iterator, ne, ne_tree_const_iterator,
};
use crate::lib::memory::{
    AllocatorIsolatePtrValueTypeTreeNode, AllocatorStringValueTypeTreeNodeMeasureUnit,
    AllocatorStringValueTypeTreeNodeUsize, AllocatorUsizeTreeNode,
    UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2,
    UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr, UniquePtrDisassemblyCollectorImpl,
    UniquePtrElementsKind, UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrI32ValueTypeTreeNodePerContextData,
    UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor,
    UniquePtrInstructionOperandValueTypeTreeNodeAssessment,
    UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner, UniquePtrLiveRange, UniquePtrPropertyKey,
    UniquePtrSlotKind, UniquePtrStringTreeNode, UniquePtrStringValueTypeTreeNodeMeasureUnit,
    UniquePtrStringValueTypeTreeNodeStringBasicString, UniquePtrStringValueTypeTreeNodeUsize,
    UniquePtrStringViewTreeNode, UniquePtrTask, UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote,
    UniquePtrU16TreeNodeU16, UniquePtrU32VectorValueTypeTreeNode, UniquePtrU8ValueTypeTreeNode,
    UniquePtrUsizeTreeNodeTreeDeleter, UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
    UniquePtrUsizeValueTypeTreeNodeJitAllocation, UniquePtrUsizeValueTypeTreeNodeWasmCodePtr,
    UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr, UniquePtrValueNodePtrTupleTreeNode, UniquePtrWasmCode,
    __construct_at_ref_3, __static_fancy_pointer_cast, __static_fancy_pointer_cast_2, allocator, allocator_traits,
    shared_ptr,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{
    TreeAssessment, TreeCodeEntryMapInfo, TreeComputeStateFromManyPredecessorsVote, TreeConstIteratorAddressRegion,
    TreeConstIteratorHeapObjectHeader, TreeConstIteratorI32ValueTypeI32,
    TreeConstIteratorInstructionOperandValueTypeAssessment, TreeConstIteratorLiveRange, TreeConstIteratorString16,
    TreeConstIteratorString16ValueTypeDisassemblyCollectorImpl, TreeConstIteratorU32ValueTypeU32,
    TreeConstIteratorUsizeValueTypeJitAllocation, TreeConstIteratorUsizeValueTypeUsize,
    TreeConstIteratorUsizeValueTypeWasmCodePtr, TreeCopyAssignTreeClosureString, TreeCopyAssignTreeClosureString_2,
    TreeCopyConstructTreeClosureUsize, TreeDefaultForegroundTaskRunner, TreeDisassemblyCollectorImpl, TreeElementsKind,
    TreeEmplaceHintUniqueClosureJitAllocation, TreeEmplaceHintUniqueClosureString16,
    TreeEmplaceHintUniqueClosureString16_2, TreeEmplaceHintUniqueClosureWasmCodePtrRef,
    TreeEmplaceHintUniqueClosureWasmCodePtrRef_2, TreeEmplaceHintUniqueClosureWasmCodeUniquePtr,
    TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr,
    TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr_2, TreeEmplaceUniqueClosureI32U8,
    TreeEmplaceUniqueClosureI32U8_2, TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand,
    TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand_2,
    TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair, TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair_2,
    TreeEmplaceUniqueClosurePageMemoryRegion, TreeEmplaceUniqueClosurePageMemoryRegion_2,
    TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit, TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2,
    TreeHeapObjectHeader, TreeI32I32Allocator, TreeI32I32PairZoneAllocator, TreeI32SlotKind, TreeI32Usize,
    TreeI32ValueNode, TreeI32ZoneIntAllocator, TreeI8CharTraitsString, TreeI8CharTraitsStringView,
    TreeInsertRangeUniqueClosureElementsKind, TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator,
    TreeInsertRangeUniqueClosureInstructionOperandValueTypeTreeConstIteratorMapConstIterator,
    TreeInsertRangeUniqueClosureInstructionOperandValueTypeTreeConstIteratorMapConstIterator_2,
    TreeInsertRangeUniqueClosurePropertyKey, TreeInsertRangeUniqueClosureStringPtr,
    TreeInsertRangeUniqueClosureStringView, TreeInsertRangeUniqueClosureU16,
    TreeInsertRangeUniqueClosureU32VectorValueTypeTreeIteratorMapIterator,
    TreeInsertRangeUniqueClosureU32VectorValueTypeTreeIteratorMapIterator_2,
    TreeInsertRangeUniqueClosureUsizeValueTypeTreeIteratorMapIterator,
    TreeInsertRangeUniqueClosureUsizeValueTypeTreeIteratorMapIterator_2,
    TreeInsertRangeUniqueClosureValueNodePtrTupleTreeConstIterator, TreeIteratorAssessment,
    TreeIteratorCodeEntryMapInfo, TreeIteratorDisassemblyCollectorImpl, TreeIteratorI32I32ValueType,
    TreeIteratorJitAllocation, TreeIteratorLiveRange, TreeIteratorMeasureUnit,
    TreeIteratorNodePtrCodeAssemblerVariableImpl, TreeIteratorOpIndex, TreeIteratorPageMemoryRegion,
    TreeIteratorSourceTextModuleDescriptorEntry_2, TreeIteratorString16, TreeIteratorTask, TreeIteratorTree,
    TreeIteratorU32U32, TreeIteratorU8, TreeIteratorWasmCodePtr, TreeIteratorWasmCodeUniquePtr, TreeJitAllocation,
    TreeMeasureUnit, TreeNodeAssessment, TreeNodeCodeEntryMapInfo, TreeNodeComputeStateFromManyPredecessorsVote,
    TreeNodeDisassemblyCollectorImpl, TreeNodeI32I32, TreeNodeI32SlotKind, TreeNodeI32Usize, TreeNodeI32ValueNode,
    TreeNodeI8CharTraitsString, TreeNodeI8CharTraitsStringView, TreeNodeJitAllocation,
    TreeNodeNodePtrCodeAssemblerVariableImpl, TreeNodePageMemoryRegion, TreeNodePerContextData,
    TreeNodePtrCodeAssemblerVariableImpl, TreeNodeSourceTextModuleDescriptorEntry_2, TreeNodeTask,
    TreeNodeU32PairVectorCallTargetVector, TreeNodeU8, TreeNodeUsizeOpIndex, TreeNodeUsizeUsize, TreeNodeWasmCodePtr,
    TreeNodeWasmCodeUniquePtr, TreeOldToNewRememberedSetStruct, TreeOpIndexOpIndexPairAllocator,
    TreeOpIndexOpIndexZoneAllocator, TreeOperandAsKeyLess, TreePageMemoryRegion, TreePerContextData, TreePropertyKey,
    TreeSegmentedTableSegment_2, TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2, TreeStartAddressLess,
    TreeString16, TreeStringBasicStringString, TreeTask, TreeTree, TreeTreeDeleterMeasureUnit,
    TreeTreeDeleterUsizeUsizeAllocator, TreeU16, TreeU32PairVectorCallTargetVector, TreeU32U32PairAllocator,
    TreeU8U8ValueType, TreeUnhandledLiveRangeOrdering, TreeUsizeOpIndex, TreeUsizeString, TreeUsizeUsizeAllocator,
    TreeUsizeUsizePairAllocator, TreeWasmCodePtr, TreeWasmCodeUniquePtr, __tree_end_node, __tree_max, __tree_min,
    __tree_node, __tree_node_2, __tree_node_base, __tree_node_destructor,
};
use crate::lib::tuple::{TupleI32Void, tuple, tuple_2, tuple_5};
use crate::lib::type_traits::{__as_transparent, integral_constant};
use crate::lib::utility::{
    DefaultThreeWayComparatorStr, DefaultThreeWayComparatorString, LazyCompareResultBuiltin, LazyCompareResultOpIndex,
    LazySynthThreeWayComparatorBuiltin, LazySynthThreeWayComparatorI32I32, LazySynthThreeWayComparatorOpIndex,
    LazySynthThreeWayComparatorStrVoid, LazySynthThreeWayComparatorStringBasicStringString,
    LazySynthThreeWayComparatorStringViewStringView, LazySynthThreeWayComparatorValueNode, PairCapturePtrConst,
    PairIsolatePtr, PairStringBasicStringConstMeasureUnit, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstUsize, PairU32VectorConst, __default_three_way_comparator, __lazy_compare_result,
    __lazy_synth_three_way_comparator, __try_key_extraction_emplace_unique_closure_2,
    __try_key_extraction_insert_range_unique_closure, __try_key_extraction_insert_range_unique_closure_pair, pair,
    piecewise_construct_t, swap_ref, swap_ref_5,
};
use crate::opaque::{
    ValueTypeDefaultForegroundTaskRunner, ValueTypeI32ZoneListPtr, ValueTypeMeasureUnit,
    ValueTypeStringBasicStringConst, ValueTypeTree, ValueTypeUsize, __value_type,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::modules::SourceTextModuleDescriptorEntry;
use crate::src::base::address_region::{AddressRegion, StartAddressLess};
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtin;
use crate::src::common::code_memory_access::{
    JitAllocation, ThreadIsolationStlAllocator, ThreadIsolationStlAllocatorJitAllocation,
};
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::compiler::backend::register_allocator::{
    ComputeStateFromManyPredecessorsVote, LiveRange, TopLevelLiveRange, UnhandledLiveRangeOrdering,
};
use crate::src::compiler::backend::register_allocator_verifier::{Assessment, OperandAsKeyLess};
use crate::src::compiler::code_assembler::{CodeAssemblerVariableImpl, ImplComparator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::memory::{
    __construct_at_isolate_ptr_pair, __construct_at_piecewise_construct_t_i32,
    __construct_at_piecewise_construct_t_string_move_tuple, __construct_at_piecewise_construct_t_string_tuple,
    __construct_at_slot_kind_tuple_pair_ref, __construct_at_top_level_live_range, __construct_at_u8_ref,
};
use crate::src::copies::lib::utility::{
    __try_key_extraction_code_assembler_variable_impl, __try_key_extraction_instruction_operand,
    __try_key_extraction_op_index, __try_key_extraction_string, __try_key_extraction_string16, __try_key_extraction_u8,
    __try_key_extraction_usize_wasm_code,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_worklists::WeakCallbackItem;
use crate::src::heap::cppgc_internal::page_memory::PageMemoryRegion;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSetStruct;
use crate::src::inspector::string_16::String16;
use crate::src::inspector::v8_console_message::V8ConsoleMessageStoragePerContextData;
use crate::src::inspector::v8_debugger_agent_impl::DisassemblyCollectorImpl;
use crate::src::libplatform::default_foreground_task_runner::DefaultForegroundTaskRunner;
use crate::src::maglev::maglev_ir::{PropertyKey, ValueNode};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::profiler::profile_generator::CodeEntryMapInfo;
use crate::src::regexp::regexp_ast::{Capture, CharacterClassStringLess, Tree};
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::zone::zone_allocator::{ZoneAllocator, ZoneAllocatorCapture, ZoneAllocatorInstructionOperandPairAssessment};
use crate::src::zone::zone_list::ZoneList;
use rt::offset_of;

impl __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit> {
    #[inline]
    pub unsafe fn construct_string_move_tuple(
        this: *mut Self,
        __na: AllocatorStringValueTypeTreeNodeMeasureUnit,
        __args: piecewise_construct_t,
        __args_3: tuple<*const basic_string<i8>>,
        __args_4: tuple_5,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorStringValueTypeTreeNodeMeasureUnit>::construct_string___value_type___tree_node_allocator(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl TreeNodePerContextData {
    #[inline]
    pub unsafe fn construct_i32(
        this: *mut Self,
        __na: allocator<Self>,
        __args: piecewise_construct_t,
        __args_3: tuple<*const i32>,
        __args_4: tuple_5,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_allocator_ref_tuple_pair_2::<
            i32,
            V8ConsoleMessageStoragePerContextData,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize> {
    #[inline]
    pub unsafe fn construct_string_tuple_string___value_type_2(
        this: *mut Self,
        __na: AllocatorStringValueTypeTreeNodeUsize,
        __args: piecewise_construct_t,
        __args_3: tuple<*const basic_string<i8>>,
        __args_4: tuple_5,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorStringValueTypeTreeNodeUsize>::construct_string___value_type___tree_node_allocator(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
            __args_4,
        );
    }
}

impl TreeNodeI32SlotKind {
    #[inline]
    pub unsafe fn construct_slot_kind(
        this: *mut Self,
        __na: *mut ZoneAllocator<Self>,
        __args: *mut pair<TupleI32Void, i32>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocator<Self>>::construct_slot_kind(__na, Self::__get_value(this), __args);
    }
}

impl TreeNodeU8 {
    #[inline]
    pub unsafe fn construct_i32(this: *mut Self, __na: allocator<Self>, __args: u8, __args_3: i32) {
        let made = __tree_node_base::new();
        rt::copy_bytes(
            this as *mut u8,
            &raw const made as *const u8,
            offset_of!(__tree_node_base, __is_black) + size_of::<bool>(),
        );
        allocator_traits::<allocator<Self>>::construct::<allocator<Self>, pair<u8, u8>, u8, i32, *mut u8, i32>(
            __na,
            Self::__get_value(this),
            __args,
            __args_3,
        );
    }
}

impl __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr> {
    #[inline]
    pub unsafe fn construct_isolate(
        this: *mut Self,
        __na: AllocatorIsolatePtrValueTypeTreeNode,
        __args: *mut PairIsolatePtr,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<AllocatorIsolatePtrValueTypeTreeNode>::construct_pair_move_allocator_ref::<
            *mut Isolate,
            shared_ptr<DefaultForegroundTaskRunner>,
        >(__na, Self::__get_value(this), __args);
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
        allocator_traits::<ZoneAllocator<Self>>::construct_move_ref::<
            *mut ZoneAllocator<Self>,
            pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
        >(__na, Self::__get_value(this), __args);
    }
}

impl __tree_node<ValueTypeI32ZoneListPtr, PairCapturePtrConst> {
    #[inline]
    pub unsafe fn construct_capture(
        this: *mut Self,
        __na: *mut ZoneAllocatorCapture,
        __args: piecewise_construct_t,
        __args_3: tuple<*const *mut Capture>,
        __args_4: tuple<*mut *mut ZoneList<i32>>,
    ) {
        *(this as *mut __tree_node_base) = __tree_node_base::new();
        allocator_traits::<ZoneAllocatorCapture>::construct_ref_9::<
            *mut ZoneAllocatorCapture,
            PairCapturePtrConst,
            piecewise_construct_t,
            tuple<*const *mut Capture>,
            tuple<*mut *mut ZoneList<i32>>,
        >(__na, Self::__get_value(this), __args, __args_3, __args_4);
    }
}

impl __tree_node_destructor<AllocatorStringValueTypeTreeNodeMeasureUnit> {
    #[inline]
    pub unsafe fn call_string___value_type___tree_node_allocator(
        this: *mut Self,
        __p: *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
    ) {
        if (*this).__value_constructed {
            allocator_traits::<AllocatorStringValueTypeTreeNodeMeasureUnit>::destroy_string_pair_measure_unit(
                *(*this).__na,
                __tree_node::<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>::__get_value(__p),
            );
        }
        if !__p.is_null() {
            allocator_traits::<AllocatorStringValueTypeTreeNodeMeasureUnit>::deallocate::<
                __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
            >((*this).__na, __p, 1);
        }
    }
}

impl TreeTreeDeleterMeasureUnit {
    #[inline]
    pub unsafe fn call_measure_unit(
        this: *mut Self,
        __ptr: *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
    ) {
        if __ptr.is_null() {
            return;
        }
        Self::call_measure_unit(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
            >((*(__ptr as *mut __tree_end_node)).__left),
        );
        let right = (*(__ptr as *mut __tree_node_base)).__right;
        allocator_traits::<AllocatorStringValueTypeTreeNodeMeasureUnit>::destroy_string_pair_measure_unit(
            *(*this).__alloc,
            __tree_node::<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>::__get_value(__ptr),
        );
        allocator_traits::<AllocatorStringValueTypeTreeNodeMeasureUnit>::deallocate::<
            __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
        >((*this).__alloc, __ptr, 1);
        Self::call_measure_unit(
            this,
            __static_fancy_pointer_cast::<
                __tree_node_base,
                __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
            >(right),
        );
    }
}

impl TreeOldToNewRememberedSetStruct {
    #[inline]
    pub unsafe fn value_comp_weak_callback_item(this: *mut Self) -> *const OldToNewRememberedSetStruct {
        &raw mut (*this).__begin_node as *const OldToNewRememberedSetStruct
    }

    /// FIXME: Make this function const qualified. Unfortunately doing so
    /// breaks existing code which uses non-const callable comparators.
    pub unsafe fn __find_equal_mut_weak_callback_item(
        this: *mut Self,
        __v: *const WeakCallbackItem,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<__tree_node<WeakCallbackItem, WeakCallbackItem>>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = Self::value_comp_weak_callback_item(this);
        let comp = __lazy_synth_three_way_comparator::<OldToNewRememberedSetStruct, WeakCallbackItem>::new(transparent);
        loop {
            let comp_res = __lazy_synth_three_way_comparator::<OldToNewRememberedSetStruct, WeakCallbackItem>::call(
                &raw const comp,
                __v,
                __tree_node::<WeakCallbackItem, WeakCallbackItem>::__get_value(nd),
            );
            if __lazy_compare_result::<OldToNewRememberedSetStruct, WeakCallbackItem>::__less_weak_callback_item(&raw const comp_res) {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<__tree_node<WeakCallbackItem, WeakCallbackItem>, __tree_end_node>(nd), &raw mut (*(nd as *mut __tree_end_node)).__left);
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<WeakCallbackItem, WeakCallbackItem>>((*(nd as *mut __tree_end_node)).__left);
            } else if __lazy_compare_result::<OldToNewRememberedSetStruct, WeakCallbackItem>::__greater_weak_callback_item(&raw const comp_res) {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(__static_fancy_pointer_cast::<__tree_node<WeakCallbackItem, WeakCallbackItem>, __tree_end_node>(nd), &raw mut (*(nd as *mut __tree_node_base)).__right);
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<WeakCallbackItem, WeakCallbackItem>>((*(nd as *mut __tree_node_base)).__right);
            } else {
                return pair::with_u1(__static_fancy_pointer_cast::<__tree_node<WeakCallbackItem, WeakCallbackItem>, __tree_end_node>(nd), node_ptr);
            }
        }
    }
}

impl TreeMeasureUnit {
    #[inline]
    pub unsafe fn destroy_measure_unit(this: *mut Self) {
        Self::destroy_with_nd_measure_unit(
            this,
            Self::__root::<__tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>>(this),
        );
    }

    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t_measure_unit(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> pair<TreeIteratorMeasureUnit, bool> {
        __try_key_extraction_string(
            TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
            __args_3,
        )
    }

    #[inline]
    pub unsafe fn destroy_with_nd_measure_unit(
        this: *mut Self,
        __nd: *mut __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
    ) {
        TreeTreeDeleterMeasureUnit::call_measure_unit(
            &mut TreeTreeDeleterMeasureUnit::new(
                &raw mut (*this).__begin_node as *mut AllocatorStringValueTypeTreeNodeMeasureUnit,
            ),
            __nd,
        );
    }

    pub unsafe fn __construct_node_string_move_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> UniquePtrStringValueTypeTreeNodeMeasureUnit {
        let na = Self::__node_alloc::<AllocatorStringValueTypeTreeNodeMeasureUnit>(this);
        let mut h = UniquePtrStringValueTypeTreeNodeMeasureUnit::with_p_move(
            allocator_traits::<AllocatorStringValueTypeTreeNodeMeasureUnit>::allocate::<
                __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
            >(na, 1),
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeMeasureUnit>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_string_move_tuple(
            UniquePtrStringValueTypeTreeNodeMeasureUnit::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*UniquePtrStringValueTypeTreeNodeMeasureUnit::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreePageMemoryRegion {
    #[inline]
    pub unsafe fn __emplace_unique_u8_ptr(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut PageMemoryRegion,
    ) -> pair<TreeIteratorPageMemoryRegion, bool> {
        __try_key_extraction_emplace_unique_closure_2::<
            TreeEmplaceUniqueClosurePageMemoryRegion,
            TreeEmplaceUniqueClosurePageMemoryRegion_2,
            *mut u8,
            *mut PageMemoryRegion,
            TreeIteratorPageMemoryRegion,
            allocator<TreeNodePageMemoryRegion>,
            TreeNodePageMemoryRegion,
        >(
            TreeEmplaceUniqueClosurePageMemoryRegion { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosurePageMemoryRegion_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }
}

impl TreeU8U8ValueType {
    #[inline]
    pub unsafe fn __emplace_unique_u8_ref(
        this: *mut Self,
        __args: *mut u8,
        __args_2: *mut i32,
    ) -> pair<TreeIteratorU8, bool> {
        __try_key_extraction_u8(
            TreeEmplaceUniqueClosureI32U8 { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureI32U8_2 { this_: this, _of: std::marker::PhantomData },
            __args,
            __args_2,
        )
    }

    pub unsafe fn __construct_node_i32(this: *mut Self, __args: u8, __args_2: i32) -> UniquePtrU8ValueTypeTreeNode {
        let na = Self::__node_alloc::<allocator<TreeNodeU8>>(this);
        let mut h = UniquePtrU8ValueTypeTreeNode::with_p_move(
            allocator_traits::<allocator<TreeNodeU8>>::allocate::<TreeNodeU8>(na, 1),
            __tree_node_destructor::<allocator<TreeNodeU8>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_u8_ref(UniquePtrU8ValueTypeTreeNode::deref(&raw const h), *na, __args, __args_2);
        (*UniquePtrU8ValueTypeTreeNode::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeNodePtrCodeAssemblerVariableImpl {
    #[inline]
    pub unsafe fn __emplace_unique_piecewise_construct_t_node(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const *mut CodeAssemblerVariableImpl>,
        __args_3: *mut tuple_5,
    ) -> pair<TreeIteratorNodePtrCodeAssemblerVariableImpl, bool> {
        __try_key_extraction_code_assembler_variable_impl(
            TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr_2 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
            __args_2,
            __args_3,
        )
    }
}

impl TreeAssessment {
    #[inline]
    pub unsafe fn __emplace_unique_instruction_operand_value_type(
        this: *mut Self,
        __args: *const pair<InstructionOperand, *mut Assessment>,
    ) -> pair<TreeIteratorAssessment, bool> {
        __try_key_extraction_instruction_operand(
            TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand {
                this_: this,
                _of: std::marker::PhantomData,
            },
            TreeEmplaceUniqueClosureInstructionOperandValueTypeAssessmentInstructionOperand_2 {
                this_: this,
                _of: std::marker::PhantomData,
            },
            __args,
        )
    }

    #[inline]
    pub unsafe fn __insert_range_unique_instruction_operand(
        this: *mut Self,
        mut __first: __map_const_iterator<TreeConstIteratorInstructionOperandValueTypeAssessment>,
        __last: __map_const_iterator<TreeConstIteratorInstructionOperandValueTypeAssessment>,
    ) {
        if eq_tree_const_iterator::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(__first, __last) {
            return;
        }
        if Self::__root::<TreeNodeAssessment>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<TreeNodeAssessment, __tree_node_base>(
                    UniquePtrInstructionOperandValueTypeTreeNodeAssessment::release(
                        &mut rt::scoped(Self::__construct_node::<
                            pair<InstructionOperand, *mut Assessment>,
                            TreeNodeAssessment,
                        >(
                            this,
                            __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::deref(
                                &raw const __first,
                            ),
                        ))
                        .0,
                    ),
                ),
            );
            __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeAssessment>(__tree_max(
            __static_fancy_pointer_cast::<TreeNodeAssessment, __tree_node_base>(Self::__root::<TreeNodeAssessment>(
                this,
            )),
        ));
        while ne_tree_const_iterator::<InstructionOperand, *mut Assessment, TreeNodeAssessment>(__first, __last) {
            __try_key_extraction_insert_range_unique_closure_pair::<
                InstructionOperand,
                *mut Assessment,
                OperandAsKeyLess,
                ZoneAllocatorInstructionOperandPairAssessment,
                __map_const_iterator<TreeConstIteratorInstructionOperandValueTypeAssessment>,
                Self,
                TreeNodeAssessment,
            >(
                TreeInsertRangeUniqueClosureInstructionOperandValueTypeTreeConstIteratorMapConstIterator {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureInstructionOperandValueTypeTreeConstIteratorMapConstIterator_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::deref(
                    &raw const __first,
                ),
            );
            __map_const_iterator::<TreeConstIteratorInstructionOperandValueTypeAssessment>::inc(&raw mut __first);
        }
    }
}

impl TreeOpIndexOpIndexPairAllocator {
    #[inline]
    pub unsafe fn __emplace_unique_op_index(
        this: *mut Self,
        __args: *const pair<OpIndex, OpIndex>,
    ) -> pair<TreeIteratorOpIndex, bool> {
        __try_key_extraction_op_index(
            TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair { this_: this, _of: std::marker::PhantomData },
            TreeEmplaceUniqueClosureOpIndexValueTypeOpIndexPair_2 { this_: this, _of: std::marker::PhantomData },
            __args,
        )
    }
}

impl TreeEmplaceUniqueClosureI32U8 {
    #[inline]
    pub unsafe fn call_u8(
        this: *const Self,
        __key: *const u8,
        __args2: *mut u8,
        __args2_3: *mut i32,
    ) -> pair<TreeIteratorU8, bool> {
        let pair { first: __parent, second: __child } = TreeU8U8ValueType::__find_equal_mut_7((*this).this_, __key);
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU8>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrU8ValueTypeTreeNode,
                h = TreeU8U8ValueType::__construct_node_i32((*this).this_, *__args2, *__args2_3)
            );
            TreeU8U8ValueType::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeU8, __tree_node_base>(UniquePtrU8ValueTypeTreeNode::get(
                    &raw const h,
                )),
            );
            r = UniquePtrU8ValueTypeTreeNode::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorU8::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureCodeAssemblerVariableImplPtrTupleNodePtr {
    #[inline]
    pub unsafe fn call_piecewise_construct_t(
        this: *const Self,
        __key: *const *mut CodeAssemblerVariableImpl,
        __args2: *const piecewise_construct_t,
        __args2_3: *mut tuple<*const *mut CodeAssemblerVariableImpl>,
        __args2_4: *mut tuple_5,
    ) -> pair<TreeIteratorNodePtrCodeAssemblerVariableImpl, bool> {
        let pair { first: __parent, second: __child } = TreeNodePtrCodeAssemblerVariableImpl::__find_equal_mut_12::<
            *mut CodeAssemblerVariableImpl,
            LazySynthThreeWayComparatorNodePtrCodeAssemblerVariableImpl,
            ImplComparator,
        >((*this).this_, __key);
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeNodePtrCodeAssemblerVariableImpl>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr,
                h = TreeNodePtrCodeAssemblerVariableImpl::__construct_node_tuple_2::<
                    *const *mut CodeAssemblerVariableImpl,
                    tuple_5,
                    TreeNodeNodePtrCodeAssemblerVariableImpl,
                >((*this).this_, *__args2, *__args2_3, *__args2_4)
            );
            TreeNodePtrCodeAssemblerVariableImpl::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeNodePtrCodeAssemblerVariableImpl, __tree_node_base>(
                    UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr::get(&raw const h),
                ),
            );
            r = UniquePtrCodeAssemblerVariableImplPtrValueTypeTreeNodeNodePtr::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorNodePtrCodeAssemblerVariableImpl::with_p(r), inserted)
    }
}

impl TreeEmplaceUniqueClosureStringMoveTupleMeasureUnit_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args2: *const piecewise_construct_t,
        __args2_2: *mut tuple<*const basic_string<i8>>,
        __args2_3: *mut tuple_5,
    ) -> pair<TreeIteratorMeasureUnit, bool> {
        rt::scoped!(
            UniquePtrStringValueTypeTreeNodeMeasureUnit,
            h = TreeMeasureUnit::__construct_node_string_move_tuple((*this).this_, __args2, __args2_2, __args2_3)
        );
        let pair { first: __parent, second: __child } = TreeMeasureUnit::__find_equal_mut_5::<
            PairStringBasicStringConstMeasureUnit,
            LazySynthThreeWayComparatorPair<
                MapValueCompareI8CharTraitsMeasureUnit,
                PairStringBasicStringConstMeasureUnit,
            >,
        >(
            (*this).this_,
            __tree_node::<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>::__get_value(
                UniquePtrStringValueTypeTreeNodeMeasureUnit::arrow(&raw const h),
            ),
        );
        let mut r = __static_fancy_pointer_cast::<
            __tree_node_base,
            __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
        >(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            TreeMeasureUnit::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<
                    __tree_node<ValueTypeMeasureUnit, PairStringBasicStringConstMeasureUnit>,
                    __tree_node_base,
                >(UniquePtrStringValueTypeTreeNodeMeasureUnit::get(&raw const h)),
            );
            r = UniquePtrStringValueTypeTreeNodeMeasureUnit::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorMeasureUnit::with_p(r), inserted)
    }
}

impl TreeWasmCodePtr {
    #[inline]
    pub unsafe fn __emplace_hint_unique_usize___value_type(
        this: *mut Self,
        __p: TreeConstIteratorUsizeValueTypeWasmCodePtr,
        __args: *mut usize,
        __args_3: *mut *mut WasmCode,
    ) -> pair<TreeIteratorWasmCodePtr, bool> {
        __try_key_extraction_usize_wasm_code(
            TreeEmplaceHintUniqueClosureWasmCodePtrRef { this_: this, __p, _of: std::marker::PhantomData },
            TreeEmplaceHintUniqueClosureWasmCodePtrRef_2 { this_: this, __p, _of: std::marker::PhantomData },
            __args,
            __args_3,
        )
    }
}

impl TreeString16 {
    #[inline]
    pub unsafe fn __emplace_hint_unique_string16(
        this: *mut Self,
        __p: TreeConstIteratorString16,
        __args: *const String16,
    ) -> pair<TreeIteratorString16, bool> {
        __try_key_extraction_string16(
            TreeEmplaceHintUniqueClosureString16 { this_: this, __p, _of: std::marker::PhantomData },
            TreeEmplaceHintUniqueClosureString16_2 { this_: this, __p, _of: std::marker::PhantomData },
            __args,
        )
    }

    pub unsafe fn __find_equal_tree_const_iterator_string16(
        this: *mut Self,
        __hint: TreeConstIteratorString16,
        __dummy: *mut *mut __tree_node_base,
        __v: *const String16,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if tree::eq_tree_const_iterator::<String16, __tree_node<String16, String16>>(
            __hint,
            TreeConstIteratorString16::from___tree_iterator(Self::end::<__tree_node<String16, String16>>(this)),
        ) || (*Self::value_comp(this)).call_3(__v, TreeConstIteratorString16::deref::<String16>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if tree::eq_tree_const_iterator::<String16, __tree_node<String16, String16>>(
                prior,
                TreeConstIteratorString16::from___tree_iterator(Self::begin::<__tree_node<String16, String16>>(this)),
            ) || {
                let object = Self::value_comp(this) as *const less<String16>;
                let a = TreeConstIteratorString16::deref::<String16>(TreeConstIteratorString16::dec(&raw mut prior));
                (*object).call_3(a, __v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<String16, String16>>(
                        prior.__ptr,
                    ))
                    .base
                    .__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut::<
                String16,
                LessVoid,
                String16,
                __lazy_synth_three_way_comparator<LessVoid, String16>,
            >(this, __v);
        }
        if (*Self::value_comp(this)).call_3(TreeConstIteratorString16::deref::<String16>(&raw const __hint), __v) {
            // check after
            // *__hint < __v
            let next = iterator::next::<TreeConstIteratorString16>(__hint, 1);
            if tree::eq_tree_const_iterator::<String16, __tree_node<String16, String16>>(
                next,
                TreeConstIteratorString16::from___tree_iterator(Self::end::<__tree_node<String16, String16>>(this)),
            ) || (*Self::value_comp(this)).call_3(__v, TreeConstIteratorString16::deref::<String16>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*TreeConstIteratorString16::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<String16, String16>>(
                            __hint.__ptr,
                        ))
                        .base
                        .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut::<
                String16,
                LessVoid,
                String16,
                __lazy_synth_three_way_comparator<LessVoid, String16>,
            >(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeEmplaceHintUniqueClosureWasmCodeUniquePtr {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut UniquePtrWasmCode,
    ) -> pair<TreeIteratorWasmCodeUniquePtr, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base>();
        let pair { first: __parent, second: __child } =
            TreeWasmCodeUniquePtr::__find_equal_tree_const_iterator((*this).this_, (*this).__p, &raw mut dummy, __key);
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeWasmCodeUniquePtr>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr,
                h = TreeWasmCodeUniquePtr::__construct_node_move::<usize, usize>((*this).this_, __args2, __args2_3)
            );
            TreeWasmCodeUniquePtr::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeWasmCodeUniquePtr, __tree_node_base>(
                    UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr::get(&raw const h),
                ),
            );
            r = UniquePtrUsizeValueTypeTreeNodeWasmCodeUniquePtr::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorWasmCodeUniquePtr::with_p(r), inserted)
    }
}

impl TreeEmplaceHintUniqueClosureJitAllocation {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *const usize,
        __args2_3: *mut JitAllocation,
    ) -> pair<TreeIteratorJitAllocation, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base>();
        let pair { first: __parent, second: __child } = TreeJitAllocation::__find_equal_tree_const_iterator_usize(
            (*this).this_,
            (*this).__p,
            &raw mut dummy,
            __key,
        );
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJitAllocation>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrUsizeValueTypeTreeNodeJitAllocation,
                h = TreeJitAllocation::__construct_node_jit_allocation((*this).this_, __args2, __args2_3)
            );
            TreeJitAllocation::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_node_base>(
                    UniquePtrUsizeValueTypeTreeNodeJitAllocation::get(&raw const h),
                ),
            );
            r = UniquePtrUsizeValueTypeTreeNodeJitAllocation::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorJitAllocation::with_p(r), inserted)
    }
}

impl TreeEmplaceHintUniqueClosureWasmCodePtrRef {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __key: *const usize,
        __args2: *mut usize,
        __args2_3: *mut *mut WasmCode,
    ) -> pair<TreeIteratorWasmCodePtr, bool> {
        let mut dummy = std::ptr::null_mut::<__tree_node_base>();
        let pair { first: __parent, second: __child } =
            TreeWasmCodePtr::__find_equal_tree_const_iterator((*this).this_, (*this).__p, &raw mut dummy, __key);
        let mut r = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeWasmCodePtr>(*__child);
        let mut inserted = false;
        if (*__child).is_null() {
            rt::scoped!(
                UniquePtrUsizeValueTypeTreeNodeWasmCodePtr,
                h = TreeWasmCodePtr::__construct_node_2::<
                    usize,
                    *mut WasmCode,
                    UniquePtrUsizeValueTypeTreeNodeWasmCodePtr,
                    TreeNodeWasmCodePtr,
                    usize,
                    *mut *mut WasmCode,
                >((*this).this_, *__args2, *__args2_3)
            );
            TreeWasmCodePtr::__insert_node_at(
                (*this).this_,
                __parent,
                __child,
                __static_fancy_pointer_cast::<TreeNodeWasmCodePtr, __tree_node_base>(
                    UniquePtrUsizeValueTypeTreeNodeWasmCodePtr::get(&raw const h),
                ),
            );
            r = UniquePtrUsizeValueTypeTreeNodeWasmCodePtr::release(&raw mut h);
            inserted = true;
        }
        pair::with_u1(TreeIteratorWasmCodePtr::with_p(r), inserted)
    }
}

impl TreeJitAllocation {
    #[inline]
    pub unsafe fn __insert_range_unique_usize(
        this: *mut Self,
        mut __first: __map_iterator<TreeIteratorJitAllocation>,
        __last: __map_iterator<TreeIteratorJitAllocation>,
    ) {
        if eq::<usize, JitAllocation, TreeNodeJitAllocation>(__first, __last) {
            return;
        }
        if Self::__root::<TreeNodeJitAllocation>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_node_base>(
                    UniquePtrUsizeValueTypeTreeNodeJitAllocation::release(
                        &mut rt::scoped(
                            Self::__construct_node_9::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(
                                this,
                                __map_iterator::<TreeIteratorJitAllocation>::deref(&raw const __first),
                            ),
                        )
                        .0,
                    ),
                ),
            );
            __map_iterator::<TreeIteratorJitAllocation>::inc(&raw mut __first);
        }
        let mut max_node = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJitAllocation>(__tree_max(
            __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_node_base>(
                Self::__root::<TreeNodeJitAllocation>(this),
            ),
        ));
        while ne::<usize, JitAllocation, TreeNodeJitAllocation>(__first, __last) {
            __try_key_extraction_insert_range_unique_closure::<
                __value_type<usize, JitAllocation>,
                MapValueCompareJitAllocationUsize,
                ThreadIsolationStlAllocatorJitAllocation,
                __map_iterator<TreeIteratorJitAllocation>,
                Self,
                TreeNodeJitAllocation,
                *mut pair<usize, JitAllocation>,
                usize,
            >(
                TreeInsertRangeUniqueClosureUsizeValueTypeTreeIteratorMapIterator {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureUsizeValueTypeTreeIteratorMapIterator_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __map_iterator::<TreeIteratorJitAllocation>::deref(&raw const __first),
            );
            __map_iterator::<TreeIteratorJitAllocation>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize___value_type(
        this: *const Self,
        __v: *const usize,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeJitAllocation>(this);
        let mut result = Self::__end_node_const(this);
        let comp = LazySynthThreeWayComparatorJitAllocationUsize::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorJitAllocationUsize::call_4(
                &raw const comp,
                *__v,
                TreeNodeJitAllocation::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJitAllocation>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeJitAllocation>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_end_node>(rt_);
            }
        }
        result
    }

    pub unsafe fn __find_equal_tree_const_iterator_usize(
        this: *mut Self,
        __hint: TreeConstIteratorUsizeValueTypeJitAllocation,
        __dummy: *mut *mut __tree_node_base,
        __v: *const usize,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if tree::eq_tree_const_iterator::<__value_type<usize, JitAllocation>, TreeNodeJitAllocation>(
            __hint,
            TreeConstIteratorUsizeValueTypeJitAllocation::from___tree_iterator(Self::end::<TreeNodeJitAllocation>(
                this,
            )),
        ) || (*Self::value_comp(this)).call_x(
            *__v,
            TreeConstIteratorUsizeValueTypeJitAllocation::deref::<pair<usize, JitAllocation>>(&raw const __hint),
        ) {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if tree::eq_tree_const_iterator::<__value_type<usize, JitAllocation>, TreeNodeJitAllocation>(
                prior,
                TreeConstIteratorUsizeValueTypeJitAllocation::from___tree_iterator(
                    Self::begin::<TreeNodeJitAllocation>(this),
                ),
            ) || {
                let object = Self::value_comp(this) as *const MapValueCompareJitAllocationUsize;
                let a = TreeConstIteratorUsizeValueTypeJitAllocation::deref::<pair<usize, JitAllocation>>(
                    TreeConstIteratorUsizeValueTypeJitAllocation::dec(&raw mut prior),
                );
                (*object).call_y(a, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, TreeNodeJitAllocation>(prior.__ptr))
                        .base
                        .__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_6(this, __v);
        }
        if (*Self::value_comp(this)).call_y(
            TreeConstIteratorUsizeValueTypeJitAllocation::deref::<pair<usize, JitAllocation>>(&raw const __hint),
            *__v,
        ) {
            // check after
            // *__hint < __v
            let next = iterator::next::<TreeConstIteratorUsizeValueTypeJitAllocation>(__hint, 1);
            if tree::eq_tree_const_iterator::<__value_type<usize, JitAllocation>, TreeNodeJitAllocation>(
                next,
                TreeConstIteratorUsizeValueTypeJitAllocation::from___tree_iterator(Self::end::<TreeNodeJitAllocation>(
                    this,
                )),
            ) || (*Self::value_comp(this)).call_x(
                *__v,
                TreeConstIteratorUsizeValueTypeJitAllocation::deref::<pair<usize, JitAllocation>>(&raw const next),
            ) {
                // *__hint < __v < *std::next(__hint)
                if (*TreeConstIteratorUsizeValueTypeJitAllocation::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, TreeNodeJitAllocation>(__hint.__ptr))
                            .base
                            .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_6(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }

    pub unsafe fn __construct_node_jit_allocation(
        this: *mut Self,
        __args: *const usize,
        __args_2: *mut JitAllocation,
    ) -> UniquePtrUsizeValueTypeTreeNodeJitAllocation {
        let na = Self::__node_alloc::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(this);
        let mut h = UniquePtrUsizeValueTypeTreeNodeJitAllocation::with_p_move(
            allocator_traits::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>::allocate::<TreeNodeJitAllocation>(
                na, 1,
            ),
            __tree_node_destructor::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_ref_3::<
            TreeNodeJitAllocation,
            ThreadIsolationStlAllocator<TreeNodeJitAllocation>,
            usize,
            JitAllocation,
            ThreadIsolationStlAllocator<TreeNodeJitAllocation>,
            *const usize,
            *mut JitAllocation,
        >(UniquePtrUsizeValueTypeTreeNodeJitAllocation::deref(&raw const h), *na, *__args, *__args_2);
        (*UniquePtrUsizeValueTypeTreeNodeJitAllocation::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeTree {
    #[inline]
    pub unsafe fn __insert_range_unique_u32(
        this: *mut Self,
        mut __first: __map_iterator<TreeIteratorTree>,
        __last: __map_iterator<TreeIteratorTree>,
    ) {
        if eq::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(__first, __last) {
            return;
        }
        if Self::__root::<__tree_node<ValueTypeTree, PairU32VectorConst>>(this).is_null() {
            Self::__insert_node_at(
                this,
                Self::__end_node(this),
                &raw mut (*Self::__end_node(this)).__left,
                __static_fancy_pointer_cast::<__tree_node<ValueTypeTree, PairU32VectorConst>, __tree_node_base>(
                    UniquePtrU32VectorValueTypeTreeNode::release(
                        &mut rt::scoped(Self::__construct_node_7(
                            this,
                            __map_iterator::<TreeIteratorTree>::deref(&raw const __first),
                        ))
                        .0,
                    ),
                ),
            );
            __map_iterator::<TreeIteratorTree>::inc(&raw mut __first);
        }
        let mut max_node =
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<ValueTypeTree, PairU32VectorConst>>(
                __tree_max(__static_fancy_pointer_cast::<
                    __tree_node<ValueTypeTree, PairU32VectorConst>,
                    __tree_node_base,
                >(Self::__root::<__tree_node<ValueTypeTree, PairU32VectorConst>>(this))),
            );
        while ne::<ConstVector<u32>, *mut Tree, __tree_node<ValueTypeTree, PairU32VectorConst>>(__first, __last) {
            __try_key_extraction_insert_range_unique_closure::<
                ValueTypeTree,
                MapValueCompareU32VectorConst,
                ZoneAllocator<PairU32VectorConst>,
                __map_iterator<TreeIteratorTree>,
                Self,
                __tree_node<ValueTypeTree, PairU32VectorConst>,
                *mut PairU32VectorConst,
                ConstVector<u32>,
            >(
                TreeInsertRangeUniqueClosureU32VectorValueTypeTreeIteratorMapIterator {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                TreeInsertRangeUniqueClosureU32VectorValueTypeTreeIteratorMapIterator_2 {
                    this_: this,
                    __max_node: &raw mut max_node,
                    _of: std::marker::PhantomData,
                },
                __map_iterator::<TreeIteratorTree>::deref(&raw const __first),
            );
            __map_iterator::<TreeIteratorTree>::inc(&raw mut __first);
        }
    }
}

impl TreeInsertRangeUniqueClosureU16 {
    #[inline]
    pub unsafe fn call_u16(this: *const Self, __key: *const u16, __val: *const u16) {
        if (*TreeU16::value_comp((*this).this_))
            .call_u16(*<__tree_node_2<u16>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(UniquePtrU16TreeNodeU16, nd = TreeU16::__construct_node_5((*this).this_, *__val));
            TreeU16::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_node_base>(UniquePtrU16TreeNodeU16::get(
                    &raw const nd,
                )),
            );
            *(*this).__max_node = UniquePtrU16TreeNodeU16::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeU16::__find_equal_mut_2((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(UniquePtrU16TreeNodeU16, nd = TreeU16::__construct_node_5((*this).this_, *__val));
                TreeU16::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node_2<u16>, __tree_node_base>(
                        UniquePtrU16TreeNodeU16::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureUsizeValueTypeTreeIteratorMapIterator {
    #[inline]
    pub unsafe fn call_usize___value_type___tree_iterator___map_iterator(
        this: *const Self,
        __key: *const usize,
        __val: *mut pair<usize, JitAllocation>,
    ) {
        if (*TreeJitAllocation::value_comp((*this).this_))
            .call_y(TreeNodeJitAllocation::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrUsizeValueTypeTreeNodeJitAllocation,
                nd = TreeJitAllocation::__construct_node_9::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(
                    (*this).this_,
                    __val
                )
            );
            TreeJitAllocation::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_node_base>(
                    UniquePtrUsizeValueTypeTreeNodeJitAllocation::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrUsizeValueTypeTreeNodeJitAllocation::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeJitAllocation::__find_equal_mut_6((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrUsizeValueTypeTreeNodeJitAllocation,
                    nd = TreeJitAllocation::__construct_node_9::<ThreadIsolationStlAllocator<TreeNodeJitAllocation>>(
                        (*this).this_,
                        __val
                    )
                );
                TreeJitAllocation::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeJitAllocation, __tree_node_base>(
                        UniquePtrUsizeValueTypeTreeNodeJitAllocation::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureU32VectorValueTypeTreeIteratorMapIterator {
    #[inline]
    pub unsafe fn call_u32_vector_value_type_tree_iterator_map_iterator(
        this: *const Self,
        __key: *const ConstVector<u32>,
        __val: *mut PairU32VectorConst,
    ) {
        if (*TreeTree::value_comp((*this).this_))
            .call_y_u32(__tree_node::<ValueTypeTree, PairU32VectorConst>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(UniquePtrU32VectorValueTypeTreeNode, nd = TreeTree::__construct_node_7((*this).this_, __val));
            TreeTree::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<ValueTypeTree, PairU32VectorConst>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<ValueTypeTree, PairU32VectorConst>, __tree_node_base>(
                    UniquePtrU32VectorValueTypeTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrU32VectorValueTypeTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeTree::__find_equal_mut_2::<
                ConstVector<u32>,
                LazySynthThreeWayComparatorU32VectorConst,
                CharacterClassStringLess,
                ConstVector<u32>,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrU32VectorValueTypeTreeNode,
                    nd = TreeTree::__construct_node_7((*this).this_, __val)
                );
                TreeTree::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<ValueTypeTree, PairU32VectorConst>, __tree_node_base>(
                        UniquePtrU32VectorValueTypeTreeNode::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureInstructionOperandValueTypeTreeConstIteratorMapConstIterator {
    #[inline]
    pub unsafe fn call_instruction_operand_value_type_tree_const_iterator_map_const_iterator(
        this: *const Self,
        __key: *const InstructionOperand,
        __val: *const pair<InstructionOperand, *mut Assessment>,
    ) {
        if (*TreeAssessment::value_comp((*this).this_))
            .call_y_instruction_operand(TreeNodeAssessment::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrInstructionOperandValueTypeTreeNodeAssessment,
                nd = TreeAssessment::__construct_node::<pair<InstructionOperand, *mut Assessment>, TreeNodeAssessment>(
                    (*this).this_,
                    __val
                )
            );
            TreeAssessment::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeAssessment, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeAssessment, __tree_node_base>(
                    UniquePtrInstructionOperandValueTypeTreeNodeAssessment::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrInstructionOperandValueTypeTreeNodeAssessment::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeAssessment::__find_equal_mut_2::<
                InstructionOperand,
                LazySynthThreeWayComparatorAssessment,
                OperandAsKeyLess,
                InstructionOperand,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrInstructionOperandValueTypeTreeNodeAssessment,
                    nd = TreeAssessment::__construct_node::<
                        pair<InstructionOperand, *mut Assessment>,
                        TreeNodeAssessment,
                    >((*this).this_, __val)
                );
                TreeAssessment::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeAssessment, __tree_node_base>(
                        UniquePtrInstructionOperandValueTypeTreeNodeAssessment::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureStringPtr {
    #[inline]
    pub unsafe fn call_string_ptr_2(this: *const Self, __key: *const basic_string<i8>, __val: *const basic_string<i8>) {
        if (*TreeI8CharTraitsString::value_comp((*this).this_))
            .call_string_2(TreeNodeI8CharTraitsString::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrStringTreeNode,
                nd = TreeI8CharTraitsString::__construct_node_string::<*const basic_string<i8>>((*this).this_, __val)
            );
            TreeI8CharTraitsString::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                    UniquePtrStringTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrStringTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI8CharTraitsString::__find_equal_mut_string_2((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrStringTreeNode,
                    nd = TreeI8CharTraitsString::__construct_node_string::<*const basic_string<i8>>(
                        (*this).this_,
                        __val
                    )
                );
                TreeI8CharTraitsString::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_node_base>(
                        UniquePtrStringTreeNode::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureStringView {
    #[inline]
    pub unsafe fn call_string_view(
        this: *const Self,
        __key: *const basic_string_view<i8, CharTraitsI8>,
        __val: *const basic_string_view<i8, CharTraitsI8>,
    ) {
        if (*TreeI8CharTraitsStringView::value_comp((*this).this_))
            .call_string_view(*TreeNodeI8CharTraitsStringView::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrStringViewTreeNode,
                nd = TreeI8CharTraitsStringView::__construct_node::<
                    TreeNodeI8CharTraitsStringView,
                    *const basic_string_view<i8, CharTraitsI8>,
                >((*this).this_, *__val)
            );
            TreeI8CharTraitsStringView::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsStringView, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeI8CharTraitsStringView, __tree_node_base>(
                    UniquePtrStringViewTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrStringViewTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI8CharTraitsStringView::__find_equal_mut_13::<i8, CharTraitsI8>((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrStringViewTreeNode,
                    nd = TreeI8CharTraitsStringView::__construct_node::<
                        TreeNodeI8CharTraitsStringView,
                        *const basic_string_view<i8, CharTraitsI8>,
                    >((*this).this_, *__val)
                );
                TreeI8CharTraitsStringView::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeI8CharTraitsStringView, __tree_node_base>(
                        UniquePtrStringViewTreeNode::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureValueNodePtrTupleTreeConstIterator {
    #[inline]
    pub unsafe fn call_value_node(
        this: *const Self,
        __key: *const tuple_2<*mut ValueNode, i32>,
        __val: *const tuple_2<*mut ValueNode, i32>,
    ) {
        if (*TreeI32ValueNode::value_comp((*this).this_))
            .call_value_node(TreeNodeI32ValueNode::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrValueNodePtrTupleTreeNode,
                nd = TreeI32ValueNode::__construct_node::<tuple_2<*mut ValueNode, i32>, TreeNodeI32ValueNode>(
                    (*this).this_,
                    __val
                )
            );
            TreeI32ValueNode::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<TreeNodeI32ValueNode, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<TreeNodeI32ValueNode, __tree_node_base>(
                    UniquePtrValueNodePtrTupleTreeNode::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrValueNodePtrTupleTreeNode::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } =
                TreeI32ValueNode::__find_equal_mut_value_node((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrValueNodePtrTupleTreeNode,
                    nd = TreeI32ValueNode::__construct_node::<tuple_2<*mut ValueNode, i32>, TreeNodeI32ValueNode>(
                        (*this).this_,
                        __val
                    )
                );
                TreeI32ValueNode::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<TreeNodeI32ValueNode, __tree_node_base>(
                        UniquePtrValueNodePtrTupleTreeNode::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureElementsKind {
    #[inline]
    pub unsafe fn call_elements_kind(this: *const Self, __key: *const ElementsKind, __val: *const ElementsKind) {
        if (*TreeElementsKind::value_comp((*this).this_))
            .call_elements_kind(*<__tree_node_2<ElementsKind>>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(UniquePtrElementsKind, nd = TreeElementsKind::__construct_node_5((*this).this_, *__val));
            TreeElementsKind::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node_2<ElementsKind>, __tree_end_node>(*(*this).__max_node),
                &raw mut (**(*this).__max_node).__right,
                __static_fancy_pointer_cast::<__tree_node_2<ElementsKind>, __tree_node_base>(
                    UniquePtrElementsKind::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrElementsKind::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreeElementsKind::__find_equal_mut_11::<
                ElementsKind,
                LessVoid,
                __lazy_synth_three_way_comparator<LessVoid, ElementsKind>,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(UniquePtrElementsKind, nd = TreeElementsKind::__construct_node_5((*this).this_, *__val));
                TreeElementsKind::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node_2<ElementsKind>, __tree_node_base>(
                        UniquePtrElementsKind::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeInsertRangeUniqueClosureInstructionOperandTreeConstIterator {
    #[inline]
    pub unsafe fn call_instruction_operand_tree_const_iterator(
        this: *const Self,
        __key: *const InstructionOperand,
        __val: *const InstructionOperand,
    ) {
        if (*TreeOperandAsKeyLess::value_comp((*this).this_))
            .call(__tree_node::<InstructionOperand, InstructionOperand>::__get_value(*(*this).__max_node), __key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor,
                nd = TreeOperandAsKeyLess::__construct_node::<
                    InstructionOperand,
                    __tree_node<InstructionOperand, InstructionOperand>,
                >((*this).this_, __val)
            );
            TreeOperandAsKeyLess::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<InstructionOperand, InstructionOperand>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<InstructionOperand, InstructionOperand>, __tree_node_base>(
                    UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor::get(
                        &raw const nd,
                    ),
                ),
            );
            *(*this).__max_node =
                UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor::release(
                    &raw mut nd,
                );
        } else {
            let pair { first: __parent, second: __child } = TreeOperandAsKeyLess::__find_equal_mut_2::<
                InstructionOperand,
                __lazy_synth_three_way_comparator<OperandAsKeyLess, InstructionOperand>,
                OperandAsKeyLess,
                InstructionOperand,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor,
                    nd = TreeOperandAsKeyLess::__construct_node::<
                        InstructionOperand,
                        __tree_node<InstructionOperand, InstructionOperand>,
                    >((*this).this_, __val)
                );
                TreeOperandAsKeyLess::__insert_node_at((*this).this_, __parent, __child, __static_fancy_pointer_cast::<__tree_node<InstructionOperand, InstructionOperand>, __tree_node_base>(UniquePtrInstructionOperandTreeNodeInstructionOperandTreeNodeZoneAllocatorTreeNodeDestructor::release(&raw mut nd)));
            }
        }
    }
}

impl TreeInsertRangeUniqueClosurePropertyKey {
    #[inline]
    pub unsafe fn call_property_key(this: *const Self, __key: *const PropertyKey, __val: *const PropertyKey) {
        if (*TreePropertyKey::value_comp((*this).this_))
            .call_property_key(*__tree_node::<PropertyKey, PropertyKey>::__get_value(*(*this).__max_node), *__key)
        {
            // __key > __max_node
            rt::scoped!(
                UniquePtrPropertyKey,
                nd = TreePropertyKey::__construct_node::<PropertyKey, __tree_node<PropertyKey, PropertyKey>>(
                    (*this).this_,
                    __val
                )
            );
            TreePropertyKey::__insert_node_at(
                (*this).this_,
                __static_fancy_pointer_cast::<__tree_node<PropertyKey, PropertyKey>, __tree_end_node>(
                    *(*this).__max_node,
                ),
                &raw mut (**(*this).__max_node).base.__right,
                __static_fancy_pointer_cast::<__tree_node<PropertyKey, PropertyKey>, __tree_node_base>(
                    UniquePtrPropertyKey::get(&raw const nd),
                ),
            );
            *(*this).__max_node = UniquePtrPropertyKey::release(&raw mut nd);
        } else {
            let pair { first: __parent, second: __child } = TreePropertyKey::__find_equal_mut::<
                PropertyKey,
                LessVoid,
                PropertyKey,
                __lazy_synth_three_way_comparator<LessVoid, PropertyKey>,
            >((*this).this_, __key);
            if (*__child).is_null() {
                rt::scoped!(
                    UniquePtrPropertyKey,
                    nd = TreePropertyKey::__construct_node::<PropertyKey, __tree_node<PropertyKey, PropertyKey>>(
                        (*this).this_,
                        __val
                    )
                );
                TreePropertyKey::__insert_node_at(
                    (*this).this_,
                    __parent,
                    __child,
                    __static_fancy_pointer_cast::<__tree_node<PropertyKey, PropertyKey>, __tree_node_base>(
                        UniquePtrPropertyKey::release(&raw mut nd),
                    ),
                );
            }
        }
    }
}

impl TreeI32I32PairZoneAllocator {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_no_lower_bound(
        this: *const Self,
        __v: *const i32,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeI32I32>(this);
        let mut result = Self::__end_node_const(this);
        let comp = LazySynthThreeWayComparatorI32I32I32::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                LazySynthThreeWayComparatorI32I32I32::call(&raw const comp, *__v, *TreeNodeI32I32::__get_value(rt_));
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>((*rt_).__right);
            } else {
                return if !(*rt_).__right.is_null() {
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_end_node>(__tree_min((*rt_).__right))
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
        let mut rt_ = Self::__root::<TreeNodeI32I32>(this);
        let mut result = Self::__end_node_const(this);
        let comp = LazySynthThreeWayComparatorI32I32I32::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                LazySynthThreeWayComparatorI32I32I32::call(&raw const comp, *__v, *TreeNodeI32I32::__get_value(rt_));
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32I32>((*rt_).__right);
            } else {
                return __static_fancy_pointer_cast::<TreeNodeI32I32, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique(this: *mut Self, __v: *const i32) -> TreeIteratorI32I32ValueType {
        TreeIteratorI32I32ValueType::with_p_void(Self::__lower_upper_bound_unique_impl_lower_bound(this, __v))
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_const(this: *const Self, __v: *const i32) -> TreeConstIteratorI32ValueTypeI32 {
        TreeConstIteratorI32ValueTypeI32::with_p_void(Self::__lower_upper_bound_unique_impl_lower_bound(this, __v))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique(this: *mut Self, __v: *const i32) -> TreeIteratorI32I32ValueType {
        TreeIteratorI32I32ValueType::with_p_void(Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v))
    }

    #[inline]
    pub unsafe fn __upper_bound_unique_const(this: *const Self, __v: *const i32) -> TreeConstIteratorI32ValueTypeI32 {
        TreeConstIteratorI32ValueTypeI32::from___tree_iterator(TreeIteratorI32I32ValueType::with_p_void(
            Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v),
        ))
    }
}

impl TreeUsizeUsizePairAllocator {
    #[inline]
    pub unsafe fn __lower_upper_bound_unique_impl_usize___value_type(
        this: *const Self,
        __v: *const usize,
    ) -> *mut __tree_end_node {
        let mut rt_ = Self::__root::<TreeNodeUsizeUsize>(this);
        let mut result = Self::__end_node_const(this);
        let comp = LazySynthThreeWayComparatorUsizeUsizeMapValueCompareUsize::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorUsizeUsizeMapValueCompareUsize::call(
                &raw const comp,
                *__v,
                *TreeNodeUsizeUsize::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<TreeNodeUsizeUsize, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeUsize>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeUsize>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return __static_fancy_pointer_cast::<TreeNodeUsizeUsize, __tree_end_node>(rt_);
            }
        }
        result
    }

    #[inline]
    pub unsafe fn __lower_bound_unique_usize(
        this: *const Self,
        __v: *const usize,
    ) -> TreeConstIteratorUsizeValueTypeUsize {
        TreeConstIteratorUsizeValueTypeUsize::with_p_void(Self::__lower_upper_bound_unique_impl_usize___value_type(
            this, __v,
        ))
    }
}

impl TreeU32U32PairAllocator {
    #[inline]
    pub unsafe fn __upper_bound_unique_const_u32(
        this: *const Self,
        __v: *const u32,
    ) -> TreeConstIteratorU32ValueTypeU32 {
        TreeConstIteratorU32ValueTypeU32::from___tree_iterator(TreeIteratorU32U32::with_p_void(
            Self::__lower_upper_bound_unique_impl_no_lower_bound(this, __v),
        ))
    }
}

impl TreeCodeEntryMapInfo {
    #[inline]
    pub unsafe fn __upper_bound_multi(this: *mut Self, __v: *const usize) -> TreeIteratorCodeEntryMapInfo {
        Self::__upper_bound_multi_with_root(
            this,
            __v,
            Self::__root::<TreeNodeCodeEntryMapInfo>(this),
            Self::__end_node(this),
        )
    }

    /// Find upper_bound place to insert
    /// Set __parent to parent of null leaf
    /// Return reference to null leaf
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<usize, CodeEntryMapInfo>,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<TreeNodeCodeEntryMapInfo>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(__v, TreeNodeCodeEntryMapInfo::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __lower_bound_multi(
        this: *mut Self,
        __v: *const usize,
        mut __root: *mut TreeNodeCodeEntryMapInfo,
        mut __result: *mut __tree_end_node,
    ) -> TreeIteratorCodeEntryMapInfo {
        while !__root.is_null() {
            if !(*Self::value_comp(this)).call_y(TreeNodeCodeEntryMapInfo::__get_value(__root), *__v) {
                __result = __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeIteratorCodeEntryMapInfo::with_p_void(__result)
    }

    pub unsafe fn __upper_bound_multi_with_root(
        this: *mut Self,
        __v: *const usize,
        mut __root: *mut TreeNodeCodeEntryMapInfo,
        mut __result: *mut __tree_end_node,
    ) -> TreeIteratorCodeEntryMapInfo {
        while !__root.is_null() {
            if (*Self::value_comp(this)).call_x(*__v, TreeNodeCodeEntryMapInfo::__get_value(__root)) {
                __result = __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeIteratorCodeEntryMapInfo::with_p_void(__result)
    }

    pub unsafe fn __equal_range_multi(
        this: *mut Self,
        __k: *const usize,
    ) -> pair<TreeIteratorCodeEntryMapInfo, TreeIteratorCodeEntryMapInfo> {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<TreeNodeCodeEntryMapInfo>(this);
        let comp = LazySynthThreeWayComparatorCodeEntryMapInfo::new(Self::value_comp(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorCodeEntryMapInfo::call_4(
                &raw const comp,
                *__k,
                TreeNodeCodeEntryMapInfo::__get_value(rt_),
            );
            if comp_res.__less_2() {
                result = __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    Self::__lower_bound_multi(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<TreeNodeCodeEntryMapInfo, __tree_end_node>(rt_),
                    ),
                    Self::__upper_bound_multi_with_root(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, TreeNodeCodeEntryMapInfo>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                );
            }
        }
        pair::with_u1(
            TreeIteratorCodeEntryMapInfo::with_p_void(result),
            TreeIteratorCodeEntryMapInfo::with_p_void(result),
        )
    }
}

impl TreeStringBasicStringString {
    #[inline]
    pub unsafe fn __assign_value_string(
        __lhs: *mut PairStringBasicStringConstStringBasicStringConst,
        __rhs: *const PairStringBasicStringConstStringBasicStringConst,
    ) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        <basic_string<i8>>::assign_str_str_2(&raw mut (*__lhs).first, &raw const (*__rhs).first);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*__lhs).second, &raw const (*__rhs).second);
    }

    #[inline]
    pub unsafe fn __assign_from_tree_string(
        this: *mut Self,
        __dest: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        __src: *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
        __assign: TreeCopyAssignTreeClosureString,
        __construct_subtree: TreeCopyAssignTreeClosureString_2,
    ) -> *mut __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst> {
        if __src.is_null() {
            Self::destroy_with_nd_value_type___tree_node_ptr(this, __dest);
            return std::ptr::null_mut::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
            >();
        }
        TreeCopyAssignTreeClosureString::call::<Self>(&raw const __assign, __tree_node::<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>::__get_value(__dest), __tree_node::<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>::__get_value(__src));
        (*(__dest as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        // If we already have a left node in the destination tree, reuse it and copy-assign recursively
        if !(*(__dest as *mut __tree_end_node)).__left.is_null() {
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_node_base,
            >(Self::__assign_from_tree_string(
                this,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__dest as *mut __tree_end_node)).__left),
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__src as *mut __tree_end_node)).__left),
                __assign,
                __construct_subtree,
            ));
            // Otherwise, we must create new nodes; copy-construct from here on
        } else if !(*(__src as *mut __tree_end_node)).__left.is_null() {
            let new_left = TreeCopyAssignTreeClosureString_2::call::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__src as *mut __tree_end_node)).__left),
            );
            (*(__dest as *mut __tree_end_node)).__left = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_node_base,
            >(new_left);
            (*(new_left as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_end_node,
            >(__dest);
        }
        // Identical to the left case above, just for the right nodes
        if !(*(__dest as *mut __tree_node_base)).__right.is_null() {
            (*(__dest as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_node_base,
            >(Self::__assign_from_tree_string(
                this,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__dest as *mut __tree_node_base)).__right),
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__src as *mut __tree_node_base)).__right),
                __assign,
                __construct_subtree,
            ));
        } else if !(*(__src as *mut __tree_node_base)).__right.is_null() {
            let new_right = TreeCopyAssignTreeClosureString_2::call::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                UniquePtrStringValueTypeTreeNodeStringBasicString,
            >(
                &raw const __construct_subtree,
                __static_fancy_pointer_cast::<
                    __tree_node_base,
                    __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                >((*(__src as *mut __tree_node_base)).__right),
            );
            (*(__dest as *mut __tree_node_base)).__right = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_node_base,
            >(new_right);
            (*(new_right as *mut __tree_node_base)).__parent = __static_fancy_pointer_cast::<
                __tree_node<ValueTypeStringBasicStringConst, PairStringBasicStringConstStringBasicStringConst>,
                __tree_end_node,
            >(__dest);
        }
        __dest
    }
}

impl TreeUsizeUsizeAllocator {
    /// This copy construction will always produce a correct red-black-tree assuming the incoming tree is correct, since we
    /// copy the exact structure 1:1. Since this is for copy construction _only_ we know that we get a correct tree. If we
    /// didn't get a correct tree, the invariants of __tree are broken and we have a much bigger problem than an improperly
    /// balanced tree.
    #[inline]
    pub unsafe fn __construct_from_tree_usize(
        this: *mut Self,
        __src: *mut __tree_node<usize, usize>,
        __construct: TreeCopyConstructTreeClosureUsize,
    ) -> *mut __tree_node<usize, usize> {
        if __src.is_null() {
            return std::ptr::null_mut::<__tree_node<usize, usize>>();
        }
        rt::scoped!(
            UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
            new_node = TreeCopyConstructTreeClosureUsize::call::<
                usize,
                UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor,
                usize,
            >(&raw const __construct, *__tree_node::<usize, usize>::__get_value(__src))
        );
        rt::scoped!(
            UniquePtrUsizeTreeNodeTreeDeleter,
            left = UniquePtrUsizeTreeNodeTreeDeleter::with_p_move(
                Self::__construct_from_tree_usize(
                    this,
                    __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(
                        (*(__src as *mut __tree_end_node)).__left
                    ),
                    __construct
                ),
                TreeTreeDeleterUsizeUsizeAllocator::new(&raw mut (*this).__begin_node as *mut AllocatorUsizeTreeNode)
            )
        );
        let right = Self::__construct_from_tree_usize(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, __tree_node<usize, usize>>(
                (*(__src as *mut __tree_node_base)).__right,
            ),
            __construct,
        );
        let new_node_ptr = UniquePtrUsizeTreeNodeUsizeTreeNodeAllocatorTreeNodeDestructor::release(&raw mut new_node);
        (*(new_node_ptr as *mut __tree_node_base)).__is_black = (*(__src as *mut __tree_node_base)).__is_black;
        (*(new_node_ptr as *mut __tree_end_node)).__left =
            __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(
                UniquePtrUsizeTreeNodeTreeDeleter::release(&raw mut left),
            );
        (*(new_node_ptr as *mut __tree_node_base)).__right =
            __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_node_base>(right);
        if !(*(new_node_ptr as *mut __tree_end_node)).__left.is_null() {
            (*(*(new_node_ptr as *mut __tree_end_node)).__left).__parent =
                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_end_node>(new_node_ptr);
        }
        if !(*(new_node_ptr as *mut __tree_node_base)).__right.is_null() {
            (*(*(new_node_ptr as *mut __tree_node_base)).__right).__parent =
                __static_fancy_pointer_cast::<__tree_node<usize, usize>, __tree_end_node>(new_node_ptr);
        }
        new_node_ptr
    }

    #[inline]
    pub unsafe fn __copy_construct_tree_usize(
        this: *mut Self,
        __src: *mut __tree_node<usize, usize>,
    ) -> *mut __tree_node<usize, usize> {
        Self::__construct_from_tree_usize(
            this,
            __src,
            TreeCopyConstructTreeClosureUsize { this_: this, _of: std::marker::PhantomData },
        )
    }
}

impl TreeU32PairVectorCallTargetVector {
    pub unsafe fn __move_assign_u32(this: *mut Self, __t: *mut Self, p2: integral_constant<bool>) {
        Self::destroy_with_nd_value_type___tree_node_ptr_3(
            this,
            __static_fancy_pointer_cast::<__tree_node_base, TreeNodeU32PairVectorCallTargetVector>(
                (*Self::__end_node(this)).__left,
            ),
        );
        (*this).__begin_node = (*__t).__begin_node;
        (*this).__end_node = (*__t).__end_node;
        Self::__move_assign_alloc(this, __t);
        (*this).__size = (*__t).__size;
        MapValueCompareU32PairVectorU32CallTargetVector::assign_move(
            &raw mut (*this).__begin_node as *mut MapValueCompareU32PairVectorU32CallTargetVector,
            &raw mut (*__t).__begin_node as *mut MapValueCompareU32PairVectorU32CallTargetVector,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left).__parent =
                __static_fancy_pointer_cast_2::<__tree_end_node>(Self::__end_node(this));
            (*__t).__begin_node = Self::__end_node(__t);
            (*Self::__end_node(__t)).__left = std::ptr::null_mut::<__tree_node_base>();
            (*__t).__size = 0;
        }
    }
}

impl TreeSegmentedTableSegment_2 {
    pub unsafe fn swap_segmented_table_segment(this: *mut Self, __t: *mut Self) {
        swap_ref::<*mut __tree_end_node>(&raw mut (*this).__begin_node, &raw mut (*__t).__begin_node);
        swap_ref::<__tree_end_node>(&raw mut (*this).__end_node, &raw mut (*__t).__end_node);
        swap_ref::<usize>(&raw mut (*this).__size, &raw mut (*__t).__size);
        swap_ref_5::<LessSegmentedTableSegment_2>(
            &raw mut (*this).__begin_node as *mut LessSegmentedTableSegment_2,
            &raw mut (*__t).__begin_node as *mut LessSegmentedTableSegment_2,
        );
        if (*this).__size == 0 {
            (*this).__begin_node = Self::__end_node(this);
        } else {
            (*(*Self::__end_node(this)).__left).__parent = Self::__end_node(this);
        }
        if (*__t).__size == 0 {
            (*__t).__begin_node = Self::__end_node(__t);
        } else {
            (*(*Self::__end_node(__t)).__left).__parent = Self::__end_node(__t);
        }
    }
}

impl TreeSourceTextModuleDescriptorEntryAstRawStringComparer_2 {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<*const AstRawString, *mut SourceTextModuleDescriptorEntry>,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<TreeNodeSourceTextModuleDescriptorEntry_2>(this);
        if !nd.is_null() {
            loop {
                if MapValueCompareSourceTextModuleDescriptorEntryAstRawStringComparer_2::call(
                    Self::value_comp(this),
                    *__v,
                    *TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(nd),
                ) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<
                            TreeNodeSourceTextModuleDescriptorEntry_2,
                            __tree_end_node,
                        >(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeSourceTextModuleDescriptorEntry_2>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent =
                        __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi(
        this: *mut Self,
        __args: *mut *const AstRawString,
        __args_2: *mut *mut SourceTextModuleDescriptorEntry,
    ) -> TreeIteratorSourceTextModuleDescriptorEntry_2 {
        rt::scoped!(
            UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2,
            h = Self::__construct_node_2::<
                *const AstRawString,
                *mut SourceTextModuleDescriptorEntry,
                *mut *const AstRawString,
                *mut *mut SourceTextModuleDescriptorEntry,
            >(this, __args, __args_2)
        );
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            TreeNodeSourceTextModuleDescriptorEntry_2::__get_value(
                UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2::arrow(&raw const h),
            ),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<TreeNodeSourceTextModuleDescriptorEntry_2, __tree_node_base>(
                UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2::get(&raw const h),
            ),
        );
        TreeIteratorSourceTextModuleDescriptorEntry_2::with_p(__static_fancy_pointer_cast_2::<
            TreeNodeSourceTextModuleDescriptorEntry_2,
        >(
            UniquePtrAstRawStringSourceTextModuleDescriptorEntry_2::release(&raw mut h),
        ))
    }
}

impl TreeTask {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<f64, UniquePtrTask>,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<TreeNodeTask>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(*__v, *TreeNodeTask::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTask>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<TreeNodeTask, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeTask>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<TreeNodeTask, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi_f64(
        this: *mut Self,
        __args: *mut f64,
        __args_2: *mut UniquePtrTask,
    ) -> TreeIteratorTask {
        rt::scoped!(
            UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor,
            h = Self::__construct_node_move::<f64, *mut f64>(this, __args, __args_2)
        );
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            TreeNodeTask::__get_value(
                UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor::arrow(&raw const h),
            ),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<TreeNodeTask, __tree_node_base>(
                UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor::get(&raw const h),
            ),
        );
        TreeIteratorTask::with_p(__static_fancy_pointer_cast_2::<TreeNodeTask>(
            UniquePtrF64ValueTypeTreeNodeF64ValueTypeTreeNodeAllocatorTreeNodeDestructor::release(&raw mut h),
        ))
    }
}

impl TreeI32Usize {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const pair<usize, i32>,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<TreeNodeI32Usize>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(*__v, *TreeNodeI32Usize::__get_value(nd)) {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32Usize>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<TreeNodeI32Usize, __tree_end_node>(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32Usize>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent = __static_fancy_pointer_cast::<TreeNodeI32Usize, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }
}

impl TreeUnhandledLiveRangeOrdering {
    pub unsafe fn __find_leaf_high(
        this: *mut Self,
        __parent: *mut *mut __tree_end_node,
        __v: *const *mut LiveRange,
    ) -> *mut *mut __tree_node_base {
        let mut nd = Self::__root::<__tree_node<*mut LiveRange, *mut LiveRange>>(this);
        if !nd.is_null() {
            loop {
                if (*Self::value_comp(this)).call(*__v, *__tree_node::<*mut LiveRange, *mut LiveRange>::__get_value(nd))
                {
                    if !(*(nd as *mut __tree_end_node)).__left.is_null() {
                        nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                            (*(nd as *mut __tree_end_node)).__left,
                        );
                    } else {
                        *__parent = __static_fancy_pointer_cast::<
                            __tree_node<*mut LiveRange, *mut LiveRange>,
                            __tree_end_node,
                        >(nd);
                        return &raw mut (**__parent).__left;
                    }
                } else if !(*(nd as *mut __tree_node_base)).__right.is_null() {
                    nd = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                        (*(nd as *mut __tree_node_base)).__right,
                    );
                } else {
                    *__parent =
                        __static_fancy_pointer_cast::<__tree_node<*mut LiveRange, *mut LiveRange>, __tree_end_node>(nd);
                    return &raw mut (*(nd as *mut __tree_node_base)).__right;
                }
            }
        }
        *__parent = Self::__end_node(this);
        &raw mut (**__parent).__left
    }

    pub unsafe fn __emplace_multi(this: *mut Self, __args: *const *mut LiveRange) -> TreeIteratorLiveRange {
        rt::scoped!(
            UniquePtrLiveRange,
            h = Self::__construct_node::<*mut LiveRange, __tree_node<*mut LiveRange, *mut LiveRange>>(this, __args)
        );
        let mut parent = std::ptr::null_mut::<__tree_end_node>();
        let child = Self::__find_leaf_high(
            this,
            &raw mut parent,
            __tree_node::<*mut LiveRange, *mut LiveRange>::__get_value(UniquePtrLiveRange::arrow(&raw const h)),
        );
        Self::__insert_node_at(
            this,
            parent,
            child,
            __static_fancy_pointer_cast::<__tree_node<*mut LiveRange, *mut LiveRange>, __tree_node_base>(
                UniquePtrLiveRange::get(&raw const h),
            ),
        );
        TreeIteratorLiveRange::with_p(__static_fancy_pointer_cast_2::<__tree_node<*mut LiveRange, *mut LiveRange>>(
            UniquePtrLiveRange::release(&raw mut h),
        ))
    }

    pub unsafe fn __erase_multi(this: *mut Self, __k: *const *mut LiveRange) -> usize {
        let mut p = Self::__equal_range_multi(this, __k);
        let mut r: usize = 0;
        while tree::ne::<*mut LiveRange, __tree_node<*mut LiveRange, *mut LiveRange>>(p.first, p.second) {
            p.first = Self::erase(this, TreeConstIteratorLiveRange::from___tree_iterator(p.first));
            r = r.wrapping_add(1);
        }
        r
    }

    pub unsafe fn __lower_bound_multi(
        this: *mut Self,
        __v: *const *mut LiveRange,
        mut __root: *mut __tree_node<*mut LiveRange, *mut LiveRange>,
        mut __result: *mut __tree_end_node,
    ) -> TreeIteratorLiveRange {
        while !__root.is_null() {
            if !(*Self::value_comp(this))
                .call(*__tree_node::<*mut LiveRange, *mut LiveRange>::__get_value(__root), *__v)
            {
                __result =
                    __static_fancy_pointer_cast::<__tree_node<*mut LiveRange, *mut LiveRange>, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeIteratorLiveRange::with_p_void(__result)
    }

    pub unsafe fn __upper_bound_multi(
        this: *mut Self,
        __v: *const *mut LiveRange,
        mut __root: *mut __tree_node<*mut LiveRange, *mut LiveRange>,
        mut __result: *mut __tree_end_node,
    ) -> TreeIteratorLiveRange {
        while !__root.is_null() {
            if (*Self::value_comp(this)).call(*__v, *__tree_node::<*mut LiveRange, *mut LiveRange>::__get_value(__root))
            {
                __result =
                    __static_fancy_pointer_cast::<__tree_node<*mut LiveRange, *mut LiveRange>, __tree_end_node>(__root);
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_end_node)).__left,
                );
            } else {
                __root = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(__root as *mut __tree_node_base)).__right,
                );
            }
        }
        TreeIteratorLiveRange::with_p_void(__result)
    }

    pub unsafe fn __equal_range_multi(
        this: *mut Self,
        __k: *const *mut LiveRange,
    ) -> pair<TreeIteratorLiveRange, TreeIteratorLiveRange> {
        let mut result = Self::__end_node(this);
        let mut rt_ = Self::__root::<__tree_node<*mut LiveRange, *mut LiveRange>>(this);
        let comp = __lazy_synth_three_way_comparator::<UnhandledLiveRangeOrdering, *mut LiveRange>::new(
            Self::value_comp(this),
        );
        while !rt_.is_null() {
            let comp_res = __lazy_synth_three_way_comparator::<UnhandledLiveRangeOrdering, *mut LiveRange>::call(
                &raw const comp,
                __k,
                __tree_node::<*mut LiveRange, *mut LiveRange>::__get_value(rt_),
            );
            if __lazy_compare_result::<UnhandledLiveRangeOrdering, *mut LiveRange>::__less_live_range(
                &raw const comp_res,
            ) {
                result =
                    __static_fancy_pointer_cast::<__tree_node<*mut LiveRange, *mut LiveRange>, __tree_end_node>(rt_);
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if __lazy_compare_result::<UnhandledLiveRangeOrdering, *mut LiveRange>::__greater_live_range(
                &raw const comp_res,
            ) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    Self::__lower_bound_multi(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                            (*(rt_ as *mut __tree_end_node)).__left,
                        ),
                        __static_fancy_pointer_cast::<__tree_node<*mut LiveRange, *mut LiveRange>, __tree_end_node>(
                            rt_,
                        ),
                    ),
                    Self::__upper_bound_multi(
                        this,
                        __k,
                        __static_fancy_pointer_cast::<__tree_node_base, __tree_node<*mut LiveRange, *mut LiveRange>>(
                            (*(rt_ as *mut __tree_node_base)).__right,
                        ),
                        result,
                    ),
                );
            }
        }
        pair::with_u1(TreeIteratorLiveRange::with_p_void(result), TreeIteratorLiveRange::with_p_void(result))
    }
}

impl TreeI32SlotKind {
    pub unsafe fn __find_equal_mut_slot_kind(
        this: *mut Self,
        __v: *const TupleI32Void,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<TreeNodeI32SlotKind>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        let transparent = __as_transparent::<TupleI32Void, i32>(*Self::value_comp(this));
        let comp = LazySynthThreeWayComparatorI32SlotKind::new(&raw const transparent);
        loop {
            let comp_res = LazySynthThreeWayComparatorI32SlotKind::call_3::<*const TupleI32Void>(
                &raw const comp,
                __v,
                TreeNodeI32SlotKind::__get_value(nd),
            );
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI32SlotKind, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32SlotKind>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI32SlotKind, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32SlotKind>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<TreeNodeI32SlotKind, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __construct_node_slot_kind(
        this: *mut Self,
        __args: *mut pair<TupleI32Void, i32>,
    ) -> UniquePtrSlotKind {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrSlotKind::with_p_move(
            allocator_traits::<ZoneAllocator<TreeNodeI32SlotKind>>::allocate::<TreeNodeI32SlotKind>(na, 1),
            __tree_node_destructor::<ZoneAllocator<TreeNodeI32SlotKind>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_slot_kind_tuple_pair_ref(UniquePtrSlotKind::deref(&raw const h), na, __args);
        (*UniquePtrSlotKind::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeI8CharTraitsString {
    pub unsafe fn __find_equal_mut_string_basic_string_str(
        this: *mut Self,
        __v: *const *const i8,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<TreeNodeI8CharTraitsString>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = LazySynthThreeWayComparatorStrVoid::call::<
                *const i8,
                *const basic_string<i8>,
                DefaultThreeWayComparatorStr,
            >(*__v, TreeNodeI8CharTraitsString::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<TreeNodeI8CharTraitsString, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }

    pub unsafe fn __count_unique_string_basic_string(this: *const Self, __k: *const basic_string<i8>) -> usize {
        let mut rt_ = Self::__root::<TreeNodeI8CharTraitsString>(this);
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorStringBasicStringString::call::<
                *const basic_string<i8>,
                *const basic_string<i8>,
                DefaultThreeWayComparatorString,
            >(__k, TreeNodeI8CharTraitsString::__get_value(rt_));
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsString>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI32ValueNode {
    pub unsafe fn __find_equal_mut_value_node(
        this: *mut Self,
        __v: *const tuple_2<*mut ValueNode, i32>,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        let mut nd = Self::__root::<TreeNodeI32ValueNode>(this);
        if nd.is_null() {
            let end = Self::__end_node(this);
            return pair::with_u1(end, &raw mut (*end).__left);
        }
        let mut node_ptr = Self::__root_ptr(this);
        loop {
            let comp_res = LazySynthThreeWayComparatorValueNode::call_2::<
                *const tuple_2<*mut ValueNode, i32>,
                strong_ordering,
                *mut ValueNode,
                i32,
            >(__v, TreeNodeI32ValueNode::__get_value(nd));
            if comp_res.__less_2() {
                if (*(nd as *mut __tree_end_node)).__left.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI32ValueNode, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_end_node)).__left,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_end_node)).__left;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32ValueNode>(
                    (*(nd as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                if (*(nd as *mut __tree_node_base)).__right.is_null() {
                    return pair::with_u1(
                        __static_fancy_pointer_cast::<TreeNodeI32ValueNode, __tree_end_node>(nd),
                        &raw mut (*(nd as *mut __tree_node_base)).__right,
                    );
                }
                node_ptr = &raw mut (*(nd as *mut __tree_node_base)).__right;
                nd = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI32ValueNode>(
                    (*(nd as *mut __tree_node_base)).__right,
                );
            } else {
                return pair::with_u1(
                    __static_fancy_pointer_cast::<TreeNodeI32ValueNode, __tree_end_node>(nd),
                    node_ptr,
                );
            }
        }
    }
}

impl TreeHeapObjectHeader {
    pub unsafe fn __find_equal_tree_const_iterator_heap_object_header(
        this: *mut Self,
        __hint: TreeConstIteratorHeapObjectHeader,
        __dummy: *mut *mut __tree_node_base,
        __v: *const *mut HeapObjectHeader,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if tree::eq_tree_const_iterator::<
            *mut HeapObjectHeader,
            __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
        >(
            __hint,
            TreeConstIteratorHeapObjectHeader::from___tree_iterator(Self::end::<
                __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(this)),
        ) || (*Self::value_comp(this))
            .call(*__v, *TreeConstIteratorHeapObjectHeader::deref::<*mut HeapObjectHeader>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if tree::eq_tree_const_iterator::<
                *mut HeapObjectHeader,
                __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(
                prior,
                TreeConstIteratorHeapObjectHeader::from___tree_iterator(Self::begin::<
                    __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                >(this)),
            ) || {
                let object = Self::value_comp(this) as *const less<*mut HeapObjectHeader>;
                let p = TreeConstIteratorHeapObjectHeader::deref::<*mut HeapObjectHeader>(
                    TreeConstIteratorHeapObjectHeader::dec(&raw mut prior),
                );
                (*object).call(*p, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(
                    prior.__ptr,
                    &raw mut (*__static_fancy_pointer_cast::<
                        __tree_end_node,
                        __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                    >(prior.__ptr))
                    .base
                    .__right,
                );
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut::<
                *mut HeapObjectHeader,
                LessVoid,
                *mut HeapObjectHeader,
                __lazy_synth_three_way_comparator<LessVoid, *mut HeapObjectHeader>,
            >(this, __v);
        }
        if (*Self::value_comp(this))
            .call(*TreeConstIteratorHeapObjectHeader::deref::<*mut HeapObjectHeader>(&raw const __hint), *__v)
        {
            // check after
            // *__hint < __v
            let next = iterator::next::<TreeConstIteratorHeapObjectHeader>(__hint, 1);
            if tree::eq_tree_const_iterator::<
                *mut HeapObjectHeader,
                __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
            >(
                next,
                TreeConstIteratorHeapObjectHeader::from___tree_iterator(Self::end::<
                    __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                >(this)),
            ) || (*Self::value_comp(this))
                .call(*__v, *TreeConstIteratorHeapObjectHeader::deref::<*mut HeapObjectHeader>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*TreeConstIteratorHeapObjectHeader::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<
                            __tree_end_node,
                            __tree_node<*mut HeapObjectHeader, *mut HeapObjectHeader>,
                        >(__hint.__ptr))
                        .base
                        .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut::<
                *mut HeapObjectHeader,
                LessVoid,
                *mut HeapObjectHeader,
                __lazy_synth_three_way_comparator<LessVoid, *mut HeapObjectHeader>,
            >(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreeStartAddressLess {
    pub unsafe fn __find_equal_tree_const_iterator_address_region(
        this: *mut Self,
        __hint: TreeConstIteratorAddressRegion,
        __dummy: *mut *mut __tree_node_base,
        __v: *const AddressRegion,
    ) -> pair<*mut __tree_end_node, *mut *mut __tree_node_base> {
        if tree::eq_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
            __hint,
            TreeConstIteratorAddressRegion::from___tree_iterator(
                Self::end::<__tree_node<AddressRegion, AddressRegion>>(this),
            ),
        ) || (*Self::value_comp(this))
            .call(*__v, *TreeConstIteratorAddressRegion::deref::<AddressRegion>(&raw const __hint))
        {
            // check before
            // __v < *__hint
            let mut prior = __hint;
            if tree::eq_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
                prior,
                TreeConstIteratorAddressRegion::from___tree_iterator(Self::begin::<
                    __tree_node<AddressRegion, AddressRegion>,
                >(this)),
            ) || {
                let object = Self::value_comp(this) as *const StartAddressLess;
                let a = *TreeConstIteratorAddressRegion::deref::<AddressRegion>(TreeConstIteratorAddressRegion::dec(
                    &raw mut prior,
                ));
                (*object).call(a, *__v)
            } {
                // *prev(__hint) < __v < *__hint
                if (*__hint.__ptr).__left.is_null() {
                    return pair::with_u1(__hint.__ptr, &raw mut (*__hint.__ptr).__left);
                }
                return pair::with_u1(prior.__ptr, &raw mut (*__static_fancy_pointer_cast::<__tree_end_node, __tree_node<AddressRegion, AddressRegion>>(prior.__ptr)).base.__right);
            }
            // __v <= *prev(__hint)
            return Self::__find_equal_mut_12::<
                AddressRegion,
                __lazy_synth_three_way_comparator<StartAddressLess, AddressRegion>,
                StartAddressLess,
            >(this, __v);
        }
        if (*Self::value_comp(this))
            .call(*TreeConstIteratorAddressRegion::deref::<AddressRegion>(&raw const __hint), *__v)
        {
            // check after
            // *__hint < __v
            let next = iterator::next::<TreeConstIteratorAddressRegion>(__hint, 1);
            if tree::eq_tree_const_iterator::<AddressRegion, __tree_node<AddressRegion, AddressRegion>>(
                next,
                TreeConstIteratorAddressRegion::from___tree_iterator(Self::end::<
                    __tree_node<AddressRegion, AddressRegion>,
                >(this)),
            ) || (*Self::value_comp(this))
                .call(*__v, *TreeConstIteratorAddressRegion::deref::<AddressRegion>(&raw const next))
            {
                // *__hint < __v < *std::next(__hint)
                if (*TreeConstIteratorAddressRegion::__get_np(&raw const __hint)).base.__right.is_null() {
                    return pair::with_u1(
                        __hint.__ptr,
                        &raw mut (*__static_fancy_pointer_cast::<
                            __tree_end_node,
                            __tree_node<AddressRegion, AddressRegion>,
                        >(__hint.__ptr))
                        .base
                        .__right,
                    );
                }
                return pair::with_u1(next.__ptr, &raw mut (*next.__ptr).__left);
            }
            // *next(__hint) <= __v
            return Self::__find_equal_mut_12::<
                AddressRegion,
                __lazy_synth_three_way_comparator<StartAddressLess, AddressRegion>,
                StartAddressLess,
            >(this, __v);
        }
        // else __v == *__hint
        *__dummy = __static_fancy_pointer_cast::<__tree_end_node, __tree_node_base>(__hint.__ptr);
        pair::with_u1(__hint.__ptr, __dummy)
    }
}

impl TreePerContextData {
    pub unsafe fn __construct_node_i32_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const i32>,
        __args_3: *mut tuple_5,
    ) -> UniquePtrI32ValueTypeTreeNodePerContextData {
        let na = Self::__node_alloc::<allocator<TreeNodePerContextData>>(this);
        let mut h = UniquePtrI32ValueTypeTreeNodePerContextData::with_p_move(
            allocator_traits::<allocator<TreeNodePerContextData>>::allocate::<TreeNodePerContextData>(na, 1),
            __tree_node_destructor::<allocator<TreeNodePerContextData>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_i32(
            UniquePtrI32ValueTypeTreeNodePerContextData::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*UniquePtrI32ValueTypeTreeNodePerContextData::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeUsizeString {
    pub unsafe fn __construct_node_string_tuple(
        this: *mut Self,
        __args: *const piecewise_construct_t,
        __args_2: *mut tuple<*const basic_string<i8>>,
        __args_3: *mut tuple_5,
    ) -> UniquePtrStringValueTypeTreeNodeUsize {
        let na = Self::__node_alloc::<AllocatorStringValueTypeTreeNodeUsize>(this);
        let mut h = UniquePtrStringValueTypeTreeNodeUsize::with_p_move(
            allocator_traits::<AllocatorStringValueTypeTreeNodeUsize>::allocate::<
                __tree_node<ValueTypeUsize, PairStringBasicStringConstUsize>,
            >(na, 1),
            __tree_node_destructor::<AllocatorStringValueTypeTreeNodeUsize>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_piecewise_construct_t_string_tuple(
            UniquePtrStringValueTypeTreeNodeUsize::deref(&raw const h),
            *na,
            *__args,
            *__args_2,
            *__args_3,
        );
        (*UniquePtrStringValueTypeTreeNodeUsize::get_deleter(&raw mut h)).__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeDefaultForegroundTaskRunner {
    pub unsafe fn __construct_node_isolate(
        this: *mut Self,
        __args: *mut PairIsolatePtr,
    ) -> UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner {
        let na = Self::__node_alloc::<AllocatorIsolatePtrValueTypeTreeNode>(this);
        let mut h = UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner::with_p_move(
            allocator_traits::<AllocatorIsolatePtrValueTypeTreeNode>::allocate::<
                __tree_node<ValueTypeDefaultForegroundTaskRunner, PairIsolatePtr>,
            >(na, 1),
            __tree_node_destructor::<AllocatorIsolatePtrValueTypeTreeNode>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_isolate_ptr_pair(
            UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner::deref(&raw const h),
            *na,
            __args,
        );
        (*UniquePtrIsolatePtrValueTypeTreeNodeDefaultForegroundTaskRunner::get_deleter(&raw mut h))
            .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeComputeStateFromManyPredecessorsVote {
    pub unsafe fn __construct_node_top_level_live_range(
        this: *mut Self,
        __args: *mut pair<*mut TopLevelLiveRange, ComputeStateFromManyPredecessorsVote>,
    ) -> UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote {
        let na = Self::__node_alloc(this);
        let mut h = UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote::with_p_move(
            allocator_traits::<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>::allocate::<
                TreeNodeComputeStateFromManyPredecessorsVote,
            >(na, 1),
            __tree_node_destructor::<ZoneAllocator<TreeNodeComputeStateFromManyPredecessorsVote>>::new(na, false),
        );
        let _h = rt::guard(&raw mut h);
        __construct_at_top_level_live_range(
            UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote::deref(&raw const h),
            na,
            __args,
        );
        (*UniquePtrTopLevelLiveRangeComputeStateFromManyPredecessorsVote::get_deleter(&raw mut h))
            .__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}

impl TreeDisassemblyCollectorImpl {
    pub unsafe fn erase_string16(
        this: *mut Self,
        __p: TreeConstIteratorString16ValueTypeDisassemblyCollectorImpl,
    ) -> TreeIteratorDisassemblyCollectorImpl {
        let np = TreeConstIteratorString16ValueTypeDisassemblyCollectorImpl::__get_np(&raw const __p);
        let r = Self::__remove_node_pointer::<TreeNodeDisassemblyCollectorImpl>(this, np);
        let na = Self::__node_alloc::<allocator<TreeNodeDisassemblyCollectorImpl>>(this);
        allocator_traits::<allocator<TreeNodeDisassemblyCollectorImpl>>::destroy_pair_6::<
            String16,
            DisassemblyCollectorImpl,
        >(
            *na,
            TreeConstIteratorString16ValueTypeDisassemblyCollectorImpl::deref::<
                pair<String16, UniquePtrDisassemblyCollectorImpl>,
            >(&raw const __p) as *mut pair<String16, UniquePtrDisassemblyCollectorImpl>,
        );
        allocator_traits::<allocator<TreeNodeDisassemblyCollectorImpl>>::deallocate::<TreeNodeDisassemblyCollectorImpl>(
            na, np, 1,
        );
        r
    }
}

impl TreeI32ZoneIntAllocator {
    pub unsafe fn __count_unique(this: *const Self, __k: *const i32) -> usize {
        let mut rt_ = Self::__root::<__tree_node_2<i32>>(this);
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorI32I32::call::<i32, i32, __default_three_way_comparator<i32>>(
                *__k,
                *<__tree_node_2<i32>>::__get_value(rt_),
            );
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>((*rt_).__right);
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
        let comp = LazySynthThreeWayComparatorUsizeOpIndexOpIndex::new_2(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorUsizeOpIndexOpIndex::call_2(
                &raw const comp,
                __k,
                TreeNodeUsizeOpIndex::__get_value(rt_),
            );
            if LazyCompareResultOpIndex::__less_op_index(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeOpIndex>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if LazyCompareResultOpIndex::__greater_op_index(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeUsizeOpIndex>(
                    (*(rt_ as *mut __tree_node_base)).__right,
                );
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeI8CharTraitsStringView {
    pub unsafe fn __count_unique_string_view(
        this: *const Self,
        __k: *const basic_string_view<i8, CharTraitsI8>,
    ) -> usize {
        let mut rt_ = Self::__root::<TreeNodeI8CharTraitsStringView>(this);
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorStringViewStringView::call_3::<
                basic_string_view<i8, CharTraitsI8>,
                i8,
                CharTraitsI8,
            >(*__k, *TreeNodeI8CharTraitsStringView::__get_value(rt_));
            if comp_res.__less_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsStringView>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if comp_res.__greater_2() {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, TreeNodeI8CharTraitsStringView>(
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
        let comp = LazySynthThreeWayComparatorBuiltin::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res =
                LazySynthThreeWayComparatorBuiltin::call(&raw const comp, __k, <__tree_node_2<i32>>::__get_value(rt_));
            if LazyCompareResultBuiltin::__less_builtin(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if LazyCompareResultBuiltin::__greater_builtin(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<i32>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}

impl TreeOpIndexOpIndexZoneAllocator {
    pub unsafe fn __count_unique(this: *const Self, __k: *const OpIndex) -> usize {
        let mut rt_ = Self::__root::<__tree_node_2<OpIndex>>(this);
        let comp = LazySynthThreeWayComparatorOpIndex::new(Self::value_comp_const(this));
        while !rt_.is_null() {
            let comp_res = LazySynthThreeWayComparatorOpIndex::call(
                &raw const comp,
                __k,
                <__tree_node_2<OpIndex>>::__get_value(rt_),
            );
            if LazyCompareResultOpIndex::__less_op_index(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<OpIndex>>(
                    (*(rt_ as *mut __tree_end_node)).__left,
                );
            } else if LazyCompareResultOpIndex::__greater_op_index(&raw const comp_res) {
                rt_ = __static_fancy_pointer_cast::<__tree_node_base, __tree_node_2<OpIndex>>((*rt_).__right);
            } else {
                return 1;
            }
        }
        0
    }
}
