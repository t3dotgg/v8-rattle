// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::experimental::redline::fast::scope;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ne_ptr, reverse_iterator};
use crate::lib::memory::{__allocator_destructor, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferPtrRecyclingZoneAllocator};
use crate::src::base::address_region;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::v8_fatal;
use crate::src::base::vector::{
    ConstVector, Vector, VectorSnapshotTableSnapshotConst_6, vector_of_initializer_list, vector_of_with_size,
};
use crate::src::compiler::turboshaft::{late_load_elimination_reducer, wasm_load_elimination_reducer};
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducer, EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer,
    EmitProjectionReducerDataViewLoweringReducerVariableReducer, EmitProjectionReducerGraphVisitorGraphVisitor,
    EmitProjectionReducerGraphVisitorReschedulingReducer,
};
use crate::src::compiler::turboshaft::assert_types_reducer::AssertTypesReducer;
use crate::src::compiler::turboshaft::block_instrumentation_reducer::BlockInstrumentationReducer;
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerStackBottom;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    Call_2, KeyData, LateLoadEliminationAnalyzerBeginBlockClosure, LateLoadEliminationReducerGraphEmitter,
    LateLoadEliminationReducer_2, MapMaskAndOr, MemoryContentTable, OnNewKey, OnValueChange,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_optimization_reducer::LoopOptimizationReducer;
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    MachineOptimizationReducer, MachineOptimizationReducerBranchEliminationReducer,
    MachineOptimizationReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::maglev_assert_types_reducer::MaglevAssertTypesReducer;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::select_lowering_reducer::{
    SelectLoweringReducer,
    SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresKeyData, MaybeRedundantStoresTable, MaybeRedundantStoresTableBeginBlockClosure, SealClosure,
    StoreObservability, StoreStoreEliminationReducer,
};
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::typed_optimizations_reducer::TypedOptimizationsReducer;
use crate::src::compiler::turboshaft::types::{Type, eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerSimplifiedOptimizationReducer;
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducerBindClosure,
    VariableReducerBindClosureEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer,
    VariableReducerBindClosureEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer,
    VariableReducerBindClosureGraphEmitter,
    VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer,
    VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer,
    VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer,
    VariableReducerVariableTable,
    VariableReducerVariableTableEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer,
    VariableReducerVariableTableEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer,
    VariableReducerVariableTableGraphEmitter,
    VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer,
    VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer,
    VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer,
    VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer,
};
use crate::src::compiler::turboshaft::wasm_gc_typed_optimization_reducer::WasmGCTypedOptimizationReducer;
use crate::src::compiler::turboshaft::wasm_in_js_inlining_reducer::WasmInJSInliningReducer;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::{
    WasmLoadEliminationAnalyzerBeginBlockClosure, WasmLoadEliminationReducer, WasmMemoryContentTable,
};
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::turboshaft::wasm_revec_reducer::WasmRevecReducer;
use crate::src::compiler::turboshaft::wasm_shuffle_reducer::WasmShuffleReducer;
use crate::src::copies::base::logging::cmp_le_impl_usize;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::turbolev_escape_analysis::{FieldValuesTrackerCreateSnapshotForClosure, ObjectField};
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::src::zone::zone_containers::{Insert, ZoneDeque, ZoneVector, ZoneVectorValueNode};
#[cfg(feature = "builtins")]
use crate::src::compiler::turboshaft::assembler::EmitProjectionReducerBytecodeHandlerReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    EmitProjectionReducerBranchEliminationReducerGraphVisitor, EmitProjectionReducerDeadCodeEliminationReducer,
    EmitProjectionReducerDuplicationOptimizationReducer,
    EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
    EmitProjectionReducerLateLoadEliminationReducer, EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor,
    EmitProjectionReducerMachineLoweringReducer, EmitProjectionReducerMachineOptimizationReducer,
    EmitProjectionReducerSelectLoweringReducer, EmitProjectionReducerStoreStoreEliminationReducer,
    EmitProjectionReducerVariableReducer, EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducerValueNumberingReducer;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
    VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestChangeCallbackTestTestBodyClosure, SnapshotTableTestChangeCallbackTestTestBodyClosure_2,
    SnapshotTableTestChangeCallbackTestTestBodyClosure_3,
    SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
    SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure_2, SnapshotTableTestKeyDataTestTestBodyData,
    TestBodyKeyData, TestBodyTable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerAssembler;

// A `SnapshotTable` stores a mapping from keys to values and creates snapshots,
// which capture the current state efficiently and allow us to return to a
// previous snapshot later. It is optimized for the case where we switch between
// similar snapshots with a closeby common ancestor.
//
// Complexity:
//   creating a snapshot   linear in the number of `Set` operations between the
//                         current state and the common ancestor of all
//                         predecessors and the current state, plus the `Set`
//                         operations from the common ancestor to all
//                         predecessors.
//   Get()                      O(1)
//   Set()                      O(1) + operator== for Value
//   seal()                     O(1)
//   new_key()                   O(1)
//   get_predecessor_value()      O(1)

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoKeyData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoChangeCallback {
    pub _empty: u8,
}

/// Place `KeyData` in a superclass to benefit from empty-base optimization.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntry<Value, KeyData> {
    pub base: KeyData,
    pub value: Value,
    /// `merge_offset` is the offset in `merge_values` where we store the
    /// merged values. It is used during merging (to know what to merge) and when
    /// calling get_predecessor_value.
    pub merge_offset: u32,
    /// Used during merging: the index of the predecessor for which we last
    /// recorded a value. This allows us to only use the last value for a given
    /// predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableEntryNoKeyData<Value> {
    pub value: Value,
    /// `merge_offset` is the offset in `merge_values` where we store the
    /// merged values. It is used during merging (to know what to merge) and when
    /// calling get_predecessor_value.
    pub merge_offset: u32,
    /// Used during merging: the index of the predecessor for which we last
    /// recorded a value. This allows us to only use the last value for a given
    /// predecessor and skip over all earlier ones.
    pub last_merged_predecessor: u32,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableEntry<Value, KeyData> {
    #[inline]
    pub unsafe fn new(value: Value, data: KeyData) -> Self {
        Self { base: data, value, merge_offset: NO_MERGE_OFFSET, last_merged_predecessor: NO_MERGED_PREDECESSOR }
    }
}

impl<Value: Copy> SnapshotTableEntryNoKeyData<Value> {
    #[inline]
    pub unsafe fn new(value: Value, data: NoKeyData) -> Self {
        Self { value, merge_offset: NO_MERGE_OFFSET, last_merged_predecessor: NO_MERGED_PREDECESSOR }
    }
}

pub const NO_MERGE_OFFSET: u32 = u32::MAX;

pub const NO_MERGED_PREDECESSOR: u32 = u32::MAX;

pub trait New<Value, KeyData>: Sized {
    unsafe fn new(value: Value, data: KeyData) -> Self;
}

impl<Value: Copy, KeyData: Copy> New<Value, KeyData> for SnapshotTableEntry<Value, KeyData> {
    #[inline(always)]
    unsafe fn new(value: Value, data: KeyData) -> Self { SnapshotTableEntry::<Value, KeyData>::new(value, data) }
}

impl<Value: Copy> New<Value, NoKeyData> for SnapshotTableEntryNoKeyData<Value> {
    #[inline(always)]
    unsafe fn new(value: Value, data: NoKeyData) -> Self { SnapshotTableEntryNoKeyData::<Value>::new(value, data) }
}

/// A `SnapshotTableKey` identifies an entry in the `SnapshotTable`. For better
/// performance, keys always have identity. The template parameter `KeyData` can
/// be used to embed additional data in the keys. A Key is implemented as a
/// pointer into the table, which also contains the `KeyData`. Therefore, keys
/// have pointer-size and are cheap to copy.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableKey<Value, KeyData, T = SnapshotTableEntryNoKeyData<Value>> {
    pub entry: *mut T,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableKeyKeyDataBool =
    SnapshotTableKey<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SnapshotTableKeyTestBodyData = SnapshotTableKey<
    i32,
    SnapshotTableTestKeyDataTestTestBodyData,
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

pub type SnapshotTableKeyNoKeyData = SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;

pub type SnapshotTableKeyKeyDataOpIndex = SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>;

pub type SnapshotTableKeyVariableData =
    SnapshotTableKey<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>;

pub type SnapshotTableKeyKeyDataOpIndex_2 = SnapshotTableKey<
    OpIndex,
    wasm_load_elimination_reducer::KeyData,
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

pub type SnapshotTableKeyMaybeRedundantStoresKeyData = SnapshotTableKey<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type SnapshotTableKeyObjectField =
    SnapshotTableKey<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTableKey<Value, KeyData, T> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn new() -> Self { Self { entry: std::ptr::null_mut::<T>(), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn with_entry(entry: *mut T) -> Self { Self { entry, _of: std::marker::PhantomData } }
}

impl<Value: Copy, KeyData: Copy> SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut KeyData { (*this).entry as *mut KeyData }

    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry.is_null() }
}

impl<Value: Copy, KeyData: Copy, T: Copy> scope::New for SnapshotTableKey<Value, KeyData, T> {
    #[inline(always)]
    unsafe fn new() -> Self { SnapshotTableKey::<Value, KeyData, T>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable<Value, KeyData = NoKeyData, T = SnapshotTableEntryNoKeyData<Value>> {
    pub zone: *mut Zone,
    pub table: ZoneDeque<T>,
    pub snapshots: ZoneDeque<SnapshotTableSnapshotData<Value, KeyData>>,
    /// While logically each snapshot has its own log, we allocate the memory as a
    /// single global log with each snapshot pointing to a section of it to reduce
    /// the number of allocations.
    pub log: ZoneVector<SnapshotTableLogEntry<Value, KeyData, T>>,
    pub root_snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub current_snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
    /// The following members are only used temporarily during a merge operation
    /// or when creating a new snapshot.
    /// They are declared here to recycle the memory, avoiding repeated
    /// Zone-allocation.
    pub merging_entries: ZoneVector<*mut T>,
    pub merge_values: ZoneVector<Value>,
    pub path: ZoneVector<*mut SnapshotTableSnapshotData<Value, KeyData>>,
    pub _of: std::marker::PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableKeyDataBool = SnapshotTable<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTable<Value, KeyData, T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        ZoneDeque::<SnapshotTableSnapshotData<Value, KeyData>>::destroy::<16, 16>(&raw mut (*this).snapshots);
        ZoneDeque::<T>::destroy::<N, M>(&raw mut (*this).table);
    }

    /// A new Snapshot is based on a list of predecessor Snapshots. If no
    /// predecessor is given, the new Snapshot is based on the initial state of the
    /// table. A single predecessor Snapshot resets the table to exactly this
    /// Snapshot. In the case of multiple Snapshots, a merge function is used to
    /// unify values that were set since the last common ancestor snapshot.
    /// The previous Snapshot needs to be closed using seal() before another one
    /// can be created.
    /// The function `change_callback` is invoked for every atomic update to a
    /// table entry as part of switching to the new snapshot and merging.
    /// Note that the callback might be invoked multiple times for the same key,
    /// because we first roll-back changes to the common ancestor and then apply
    /// the merge function. The second update will have the new value of the first
    /// update as old value. We should not rely on the exact sequence of updates,
    /// only on the fact that the updates collectively transform the table into the
    /// new state. The motivation for this feature are secondary indices that need
    /// to be kept in sync with the main table.
    #[inline]
    pub unsafe fn start_new_snapshot<ChangeCallback: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: *const ChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<ChangeCallback> + ReplaySnapshot<Value, KeyData, ChangeCallback>,
    {
        Self::move_to_new_snapshot::<ChangeCallback>(this, predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list<ChangeCallback: Copy>(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: *const ChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<ChangeCallback> + ReplaySnapshot<Value, KeyData, ChangeCallback>,
    {
        Self::start_new_snapshot::<ChangeCallback>(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<Value, KeyData>>(predecessors),
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_snapshot_table_snapshot(
        this: *mut Self,
        parent: SnapshotTableSnapshot<Value, KeyData>,
        change_callback: *const NoChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<NoChangeCallback> + ReplaySnapshot<Value, KeyData, NoChangeCallback>,
    {
        Self::start_new_snapshot_initializer_list::<NoChangeCallback>(
            this,
            initializer_list::<SnapshotTableSnapshot<Value, KeyData>> {
                __begin: &[parent] as *const [SnapshotTableSnapshot<Value, KeyData>; 1]
                    as *const SnapshotTableSnapshot<Value, KeyData>,
                __size: 1,
            },
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_with_change_callback<MergeFun: Copy, ChangeCallback: Copy, U: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: *const MergeFun,
        change_callback: *const ChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<ChangeCallback>
            + ReplaySnapshot<Value, KeyData, ChangeCallback>
            + MergePredecessors<Value, KeyData, MergeFun, ChangeCallback, U>,
    {
        Self::start_new_snapshot::<ChangeCallback>(this, predecessors, change_callback);
        <Self as MergePredecessors<Value, KeyData, MergeFun, ChangeCallback, U>>::merge_predecessors(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone)
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        (*this).zone = zone;
        (*this).table = ZoneDeque::<T>::new((*this).zone);
        (*this).snapshots = ZoneDeque::<SnapshotTableSnapshotData<Value, KeyData>>::new((*this).zone);
        (*this).log = ZoneVector::<SnapshotTableLogEntry<Value, KeyData, T>>::new((*this).zone);
        (*this).merging_entries = ZoneVector::<*mut T>::new((*this).zone);
        (*this).merge_values = ZoneVector::<Value>::new((*this).zone);
        (*this).path = ZoneVector::<*mut SnapshotTableSnapshotData<Value, KeyData>>::new((*this).zone);
        (*this).root_snapshot =
            Self::new_snapshot(this, std::ptr::null_mut::<SnapshotTableSnapshotData<Value, KeyData>>());
        SnapshotTableSnapshotData::<Value, KeyData>::seal((*this).root_snapshot, 0);
        (*this).current_snapshot = (*this).root_snapshot;
    }

    /// The initial value is independent of the snapshot mechanism. Creating a key
    /// with a certain initial value later has the same effect as creating the key
    /// before all modifications to the table.
    /// Keys have identity, and the data embedded in the key is mutable.
    #[inline]
    pub unsafe fn new_key_with_initial_value_2<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, T>
    where
        SplitBufferConstructTransaction<
            *mut T,
            RecyclingZoneAllocator<*mut T>,
            SplitBufferPtrRecyclingZoneAllocator<*mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut T, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::<Value, KeyData, T>::with_entry(
            DequeRecyclingZoneAllocator::<T>::emplace_back_snapshot_table_entry::<N>(
                &raw mut (*this).table.base,
                &mut <T as New<Value, KeyData>>::new(initial_value, data),
            ),
        )
    }

    #[inline]
    pub unsafe fn new_key_with_initial_value<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, T>
    where
        SplitBufferConstructTransaction<
            *mut T,
            RecyclingZoneAllocator<*mut T>,
            SplitBufferPtrRecyclingZoneAllocator<*mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut T, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::<Value, KeyData, T>::with_entry(
            DequeRecyclingZoneAllocator::<T>::emplace_back_snapshot_table_entry_2::<N>(
                &raw mut (*this).table.base,
                &mut <T as New<Value, KeyData>>::new(initial_value, data),
            ),
        )
    }

    /// Returns true if {current_snapshot} is sealed.
    #[inline]
    pub unsafe fn is_sealed(this: *mut Self) -> bool {
        SnapshotTableSnapshotData::<Value, KeyData>::is_sealed((*this).current_snapshot)
    }

    #[inline]
    pub unsafe fn new_snapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTableSnapshotData<Value, KeyData>,
    ) -> *mut SnapshotTableSnapshotData<Value, KeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        DequeRecyclingZoneAllocator::<SnapshotTableSnapshotData<Value, KeyData>>::emplace_back(
            &raw mut (*this).snapshots.base,
            &raw mut parent,
            &mut ZoneVector::<SnapshotTableLogEntry<Value, KeyData, T>>::size(&raw const (*this).log),
        )
    }

    #[inline]
    pub unsafe fn log_entries(
        this: *mut Self,
        s: *mut SnapshotTableSnapshotData<Value, KeyData>,
    ) -> Vector<SnapshotTableLogEntry<Value, KeyData, T>> {
        vector_of_with_size::<
            *mut SnapshotTableLogEntry<Value, KeyData, T>,
            Vector<SnapshotTableLogEntry<Value, KeyData, T>>,
        >(
            ZoneVector::<SnapshotTableLogEntry<Value, KeyData, T>>::index(&raw mut (*this).log, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }

    pub unsafe fn move_to_new_snapshot<ChangeCallback: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: *const ChangeCallback,
    ) -> *mut SnapshotTableSnapshotData<Value, KeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<ChangeCallback> + ReplaySnapshot<Value, KeyData, ChangeCallback>,
    {
        let mut common_ancestor: *mut SnapshotTableSnapshotData<Value, KeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot;
        } else {
            common_ancestor = (*predecessors.front()).data;
            let range = predecessors.sub_vector_from(1);
            for s in rt::values(range.begin(), range.end()) {
                common_ancestor = SnapshotTableSnapshotData::<Value, KeyData>::common_ancestor(common_ancestor, s.data);
            }
        }
        let go_back_to =
            SnapshotTableSnapshotData::<Value, KeyData>::common_ancestor(common_ancestor, (*this).current_snapshot);
        while (*this).current_snapshot != go_back_to {
            <Self as RevertCurrentSnapshot<ChangeCallback>>::revert_current_snapshot(this, change_callback);
        }
        // Replay to common_ancestor.
        ZoneVector::<*mut SnapshotTableSnapshotData<Value, KeyData>>::clear(&raw mut (*this).path);
        let mut s = common_ancestor;
        while s != go_back_to {
            ZoneVector::<*mut SnapshotTableSnapshotData<Value, KeyData>>::push_back(
                &raw mut (*this).path,
                &raw const s,
            );
            s = (*s).parent;
        }
        let range = reversed::<
            *mut ZoneVector<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            reverse_iterator<*mut *mut SnapshotTableSnapshotData<Value, KeyData>>,
            ZoneVector<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >(&raw mut (*this).path);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<*mut SnapshotTableSnapshotData<Value, KeyData>>(begin, end) {
            let mut s = *begin.deref();
            <Self as ReplaySnapshot<Value, KeyData, ChangeCallback>>::replay_snapshot(this, s, change_callback);
            reverse_iterator::<*mut *mut SnapshotTableSnapshotData<Value, KeyData>>::inc_3(&raw mut begin);
        }
        let new_snapshot = Self::new_snapshot(this, common_ancestor);
        (*this).current_snapshot = new_snapshot;
        new_snapshot
    }
}

#[cfg(feature = "unittests")]
pub type SnapshotTableTestBodyData = SnapshotTable<
    i32,
    SnapshotTableTestKeyDataTestTestBodyData,
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

pub type SnapshotTableNoKeyData = SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;

pub type SnapshotTableKeyDataOpIndex = SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>;

pub type SnapshotTableVariableData = SnapshotTable<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>;

pub type SnapshotTableKeyDataOpIndex_2 = SnapshotTable<
    OpIndex,
    wasm_load_elimination_reducer::KeyData,
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

pub type SnapshotTableMaybeRedundantStoresKeyData = SnapshotTable<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type SnapshotTableObjectField =
    SnapshotTable<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableSnapshot<Value, KeyData = NoKeyData> {
    pub data: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTableSnapshotData<Value, KeyData>) -> Self {
        Self { data, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_ptr(data: *mut SnapshotTableSnapshotData<Value, KeyData>) -> Self {
        Self { data, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeSnapshot<Value, KeyData = NoKeyData> {
    pub data: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> MaybeSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data.is_null() }

    #[inline]
    pub unsafe fn value(self) -> SnapshotTableSnapshot<Value, KeyData> {
        SnapshotTableSnapshot::<Value, KeyData>::from_ptr(self.data)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { data: std::ptr::null_mut::<SnapshotTableSnapshotData<Value, KeyData>>(), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn with_snapshot(snapshot: SnapshotTableSnapshot<Value, KeyData>) -> Self {
        Self { data: snapshot.data, _of: std::marker::PhantomData }
    }
}

impl MaybeSnapshot<*const ValueNode> {
    #[inline]
    pub unsafe fn set(this: *mut Self, snapshot: SnapshotTableSnapshot<*const ValueNode>) {
        (*this).data = snapshot.data;
    }
}

pub const INVALID_OFFSET: usize = usize::MAX;

impl SnapshotTableNoKeyData {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_test_body_closure<MergeFun: Copy, ChangeCallback: Copy>(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        merge_fun: *const MergeFun,
        change_callback: *const ChangeCallback,
    ) where
        Self: RevertCurrentSnapshot<ChangeCallback>
            + ReplaySnapshot<i32, NoKeyData, ChangeCallback>
            + MergePredecessors<i32, NoKeyData, MergeFun, ChangeCallback, ()>,
    {
        Self::start_new_snapshot_with_change_callback::<MergeFun, ChangeCallback, ()>(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<i32>>(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn revert_current_snapshot_test_body_closure<ChangeCallback: Copy>(
        this: *mut Self,
        change_callback: *const ChangeCallback,
    ) where
        ChangeCallback: snapshot_table_unittest::Call,
    {
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed::<
            Vector<SnapshotTableLogEntryNoKeyData>,
            reverse_iterator<*mut SnapshotTableLogEntryNoKeyData>,
            Vector<SnapshotTableLogEntryNoKeyData>,
        >(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<SnapshotTableLogEntryNoKeyData>(begin, end) {
            let entry = begin.deref() as *const SnapshotTableLogEntryNoKeyData;
            <ChangeCallback as snapshot_table_unittest::Call>::call(
                change_callback,
                SnapshotTableKeyNoKeyData::with_entry((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTableLogEntryNoKeyData>::inc_3(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn replay_snapshot_test_body_closure<ChangeCallback: Copy>(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<i32>,
        change_callback: *const ChangeCallback,
    ) where
        ChangeCallback: snapshot_table_unittest::Call,
    {
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            <ChangeCallback as snapshot_table_unittest::Call>::call(
                change_callback,
                SnapshotTableKeyNoKeyData::with_entry((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }
}

impl<Value: Copy, KeyData: Copy> SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>> {
    #[inline]
    pub unsafe fn seal_2(this: *mut Self) -> SnapshotTableSnapshot<Value, KeyData> {
        SnapshotTableSnapshotData::<Value, KeyData>::seal(
            (*this).current_snapshot,
            ZoneVector::<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>::size(
                &raw const (*this).log,
            ),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntry<Value, KeyData>>::begin(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntry<Value, KeyData>>::end(&raw mut (*this).merging_entries),
        ) {
            (*entry).last_merged_predecessor = SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR;
            (*entry).merge_offset = SNAPSHOT_TABLE_NO_MERGE_OFFSET;
        }
        ZoneVector::<Value>::clear(&raw mut (*this).merge_values);
        ZoneVector::<*mut SnapshotTableEntry<Value, KeyData>>::clear(&raw mut (*this).merging_entries);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot).log_begin == (*(*this).current_snapshot).log_end {
            let parent = (*(*this).current_snapshot).parent;
            DequeRecyclingZoneAllocator::<SnapshotTableSnapshotData<Value, KeyData>>::pop_back::<16>(
                &raw mut (*this).snapshots.base,
            );
            (*this).current_snapshot = parent;
            return SnapshotTableSnapshot::new(parent);
        }
        SnapshotTableSnapshot::new((*this).current_snapshot)
    }

    #[inline]
    pub unsafe fn get_2(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
    ) -> *const Value {
        &raw const (*key.entry).value
    }

    /// Returns the value associated to {key} in its {predecessor_index}th
    /// predecessor (where "predecessor" refers to the predecessors that were
    /// passed to start_new_snapshot when creating the current snapshot).
    /// This function should only be used if the snapshot was started with a merge
    /// function.
    /// If {key} wasn't merged but was Set in the current snapshot, then
    /// the newly set value will be returned rather than the predecessor value.
    #[inline]
    pub unsafe fn get_predecessor_value_2(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        predecessor_index: i32,
    ) -> *const Value {
        if (*key.entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            return Self::get_2(this, key);
        }
        ZoneVector::<Value>::index(
            &raw mut (*this).merge_values,
            (*key.entry).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }

    #[inline]
    pub unsafe fn revert_current_snapshot<ChangeCallback: Copy>(this: *mut Self, change_callback: *const ChangeCallback)
    where
        ChangeCallback: Call<Value, KeyData>,
    {
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed::<
            Vector<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>,
            reverse_iterator<*mut SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>,
            Vector<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>,
        >(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>(begin, end) {
            let entry =
                begin.deref() as *const SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>;
            <ChangeCallback as Call<Value, KeyData>>::call(
                change_callback,
                SnapshotTableKey::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::with_entry(
                    (*entry).table_entry,
                ),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>::inc_3(
                &raw mut begin,
            );
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
    }

    #[inline]
    pub unsafe fn replay_snapshot<ChangeCallback: Copy>(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
        change_callback: *const ChangeCallback,
    ) where
        ChangeCallback: Call<Value, KeyData>,
    {
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            <ChangeCallback as Call<Value, KeyData>>::call(
                change_callback,
                SnapshotTableKey::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::with_entry(
                    (*entry).table_entry,
                ),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn record_merge_value(
        this: *mut Self,
        entry: *mut SnapshotTableEntry<Value, KeyData>,
        value: *const Value,
        predecessor_index: u32,
        predecessor_count: u32,
    ) where
        ZoneVector<Value>: Insert<Value>,
    {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            let _cmp = cmp_le_impl_usize(
                ZoneVector::<Value>::size(&raw const (*this).merge_values).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector::<Value>::size(&raw const (*this).merge_values) as u32;
            ZoneVector::<*mut SnapshotTableEntry<Value, KeyData>>::push_back_move(
                &raw mut (*this).merging_entries,
                &mut { entry },
            );
            <ZoneVector<Value> as Insert<Value>>::insert(
                &raw mut (*this).merge_values,
                ZoneVector::<Value>::end(&raw mut (*this).merge_values),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector::<Value>::index(
            &raw mut (*this).merge_values,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }

    pub unsafe fn merge_predecessors<MergeFun: Copy, T: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: *const MergeFun,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosure<T, Value, KeyData, MergeFun>,
    ) where
        ZoneVector<Value>: Insert<Value>,
        MergeFun: late_load_elimination_reducer::Call<Value, KeyData>,
        Self: Set_2<Value, KeyData>,
        T: OnValueChange<Value, KeyData>,
    {
        let _cmp = cmp_le_impl_usize(predecessors.size(), u32::MAX);
        rt::check!(_cmp, v8_fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed::<
                    Vector<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>,
                    reverse_iterator<*mut SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>,
                    Vector<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>,
                >(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_ptr::<SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>(begin, end) {
                    let entry = begin.deref()
                        as *const SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTableLogEntry<Value, KeyData, SnapshotTableEntry<Value, KeyData>>>::inc_3(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntry<Value, KeyData>>::begin(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntry<Value, KeyData>>::end(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKey::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::with_entry(entry);
            let value = <MergeFun as late_load_elimination_reducer::Call<Value, KeyData>>::call(
                merge_fun,
                key,
                vector_of_with_size::<*const Value, ConstVector<Value>>(
                    ZoneVector::<Value>::index(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if <Self as Set_2<Value, KeyData>>::set(this, key, value) {
                ChangeTrackingSnapshotTableStartNewSnapshotClosure::<T, Value, KeyData, MergeFun>::call(
                    change_callback,
                    key,
                    old_value,
                    (*entry).value,
                );
            }
        }
    }
}

impl<Value: Copy> SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>> {
    #[inline]
    pub unsafe fn seal(this: *mut Self) -> SnapshotTableSnapshot<Value> {
        <SnapshotTableSnapshotData<Value>>::seal(
            (*this).current_snapshot,
            ZoneVector::<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>::size(
                &raw const (*this).log,
            ),
        );
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<Value>>::begin(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<Value>>::end(&raw mut (*this).merging_entries),
        ) {
            (*entry).last_merged_predecessor = SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR;
            (*entry).merge_offset = SNAPSHOT_TABLE_NO_MERGE_OFFSET;
        }
        ZoneVector::<Value>::clear(&raw mut (*this).merge_values);
        ZoneVector::<*mut SnapshotTableEntryNoKeyData<Value>>::clear(&raw mut (*this).merging_entries);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot).log_begin == (*(*this).current_snapshot).log_end {
            let parent = (*(*this).current_snapshot).parent;
            DequeRecyclingZoneAllocator::<SnapshotTableSnapshotData<Value>>::pop_back::<16>(
                &raw mut (*this).snapshots.base,
            );
            (*this).current_snapshot = parent;
            return <SnapshotTableSnapshot<Value>>::new(parent);
        }
        <SnapshotTableSnapshot<Value>>::new((*this).current_snapshot)
    }

    #[inline]
    pub unsafe fn get(
        this: *const Self,
        key: SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>,
    ) -> *const Value {
        &raw const (*key.entry).value
    }

    #[inline]
    pub unsafe fn get_predecessor_value(
        this: *mut Self,
        key: SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>,
        predecessor_index: i32,
    ) -> *const Value {
        if (*key.entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            return Self::get(this, key);
        }
        ZoneVector::<Value>::index(
            &raw mut (*this).merge_values,
            (*key.entry).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }

    #[inline]
    pub unsafe fn new_key<const N: usize>(
        this: *mut Self,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableEntryNoKeyData<Value>,
            RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableEntryNoKeyData<Value>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntryNoKeyData<Value>>>,
            SnapshotTableEntryNoKeyData<Value>,
        >: rt::Destroy,
    {
        Self::new_key_with_initial_value_2::<N>(this, NoKeyData { _empty: 0 }, initial_value)
    }

    #[inline]
    pub unsafe fn revert_current_snapshot_no_change_callback(
        this: *mut Self,
        change_callback: *const NoChangeCallback,
    ) {
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed::<
            Vector<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>,
            reverse_iterator<*mut SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>,
            Vector<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>,
        >(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>(begin, end) {
            let entry =
                begin.deref() as *const SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>;
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>::inc_3(
                &raw mut begin,
            );
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
    }

    #[inline]
    pub unsafe fn replay_snapshot_no_change_callback(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value>,
        change_callback: *const NoChangeCallback,
    ) {
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn record_merge_value_2(
        this: *mut Self,
        entry: *mut SnapshotTableEntryNoKeyData<Value>,
        value: *const Value,
        predecessor_index: u32,
        predecessor_count: u32,
    ) where
        ZoneVector<Value>: Insert<Value>,
    {
        if predecessor_index == (*entry).last_merged_predecessor {
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            let _cmp = cmp_le_impl_usize(
                ZoneVector::<Value>::size(&raw const (*this).merge_values).wrapping_add(predecessor_count as usize),
                u32::MAX,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector::<Value>::size(&raw const (*this).merge_values) as u32;
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<Value>>::push_back_move(
                &raw mut (*this).merging_entries,
                &mut { entry },
            );
            <ZoneVector<Value> as Insert<Value>>::insert(
                &raw mut (*this).merge_values,
                ZoneVector::<Value>::end(&raw mut (*this).merge_values),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector::<Value>::index(
            &raw mut (*this).merge_values,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }

    pub unsafe fn merge_predecessors_snapshot_table_snapshot<MergeFun: Copy, T: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value>>,
        merge_fun: *const MergeFun,
        change_callback: *const NoChangeCallback,
    ) where
        ZoneVector<Value>: Insert<Value>,
        MergeFun: Call_2<Value, T>,
        Self: Set<Value>,
    {
        let _cmp = cmp_le_impl_usize(predecessors.size(), u32::MAX);
        rt::check!(_cmp, v8_fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed::<
                    Vector<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>,
                    reverse_iterator<*mut SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>,
                    Vector<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>,
                >(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_ptr::<SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>(begin, end)
                {
                    let entry = begin.deref()
                        as *const SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>;
                    Self::record_merge_value_2(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTableLogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>::inc_3(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<Value>>::begin(&raw mut (*this).merging_entries),
            ZoneVector::<*mut SnapshotTableEntryNoKeyData<Value>>::end(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKey::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::with_entry(entry);
            let value = <MergeFun as Call_2<Value, T>>::call(
                merge_fun,
                key,
                vector_of_with_size::<*const Value, ConstVector<Value>>(
                    ZoneVector::<Value>::index(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            <Self as Set<Value>>::set(this, key, value);
        }
    }
}

impl SnapshotTable<bool> {
    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set_bool(this: *mut Self, key: SnapshotTableKey<bool, NoKeyData>, new_value: bool) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<bool>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<bool, NoKeyData, SnapshotTableEntryNoKeyData<bool>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTable<*const ValueNode> {
    #[inline]
    pub unsafe fn set_value_node(
        this: *mut Self,
        key: SnapshotTableKey<*const ValueNode, NoKeyData>,
        new_value: *const ValueNode,
    ) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<*const ValueNode>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<*const ValueNode, NoKeyData, SnapshotTableEntryNoKeyData<*const ValueNode>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTable<MapMaskAndOr> {
    #[inline]
    pub unsafe fn set_map_mask_and_or(
        this: *mut Self,
        key: SnapshotTableKey<MapMaskAndOr, NoKeyData>,
        new_value: MapMaskAndOr,
    ) -> bool {
        if (*key.entry).value.eq(new_value) {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<MapMaskAndOr>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<MapMaskAndOr, NoKeyData, SnapshotTableEntryNoKeyData<MapMaskAndOr>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl<KeyData: Copy> SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) -> bool {
        if (*key.entry).value.eq(new_value) {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTableMaybeRedundantStoresKeyData {
    #[inline]
    pub unsafe fn set_store_observability(
        this: *mut Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        new_value: StoreObservability,
    ) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntryMaybeRedundantStoresKeyData>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntryMaybeRedundantStoresKeyData {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTable<Type> {
    #[inline]
    pub unsafe fn set_type(this: *mut Self, key: SnapshotTableKey<Type, NoKeyData>, new_value: Type) -> bool {
        if eq(&raw const (*key.entry).value, &raw const new_value) {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<Type>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<Type, NoKeyData, SnapshotTableEntryNoKeyData<Type>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTable<*mut ValueNode> {
    #[inline]
    pub unsafe fn set_value_node(
        this: *mut Self,
        key: SnapshotTableKey<*mut ValueNode, NoKeyData>,
        new_value: *mut ValueNode,
    ) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<*mut ValueNode>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<*mut ValueNode, NoKeyData, SnapshotTableEntryNoKeyData<*mut ValueNode>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTableObjectField {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, key: SnapshotTableKeyObjectField, new_value: *mut ValueNode) -> bool {
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntryObjectField>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntryObjectField {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }

    #[inline]
    pub unsafe fn revert_current_snapshot_value_node(this: *mut Self, change_callback: *const NoChangeCallback) {
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed::<
            Vector<SnapshotTableLogEntryObjectField>,
            reverse_iterator<*mut SnapshotTableLogEntryObjectField>,
            Vector<SnapshotTableLogEntryObjectField>,
        >(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_ptr::<SnapshotTableLogEntryObjectField>(begin, end) {
            let entry = begin.deref() as *const SnapshotTableLogEntryObjectField;
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut SnapshotTableLogEntryObjectField>::inc_3(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
    }

    #[inline]
    pub unsafe fn replay_snapshot_object_field(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
        change_callback: *const NoChangeCallback,
    ) {
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors_value_node(
        this: *mut Self,
        predecessors: VectorSnapshotTableSnapshotConst_6,
        merge_fun: *const FieldValuesTrackerCreateSnapshotForClosure,
        change_callback: *const NoChangeCallback,
    ) {
        let _cmp = cmp_le_impl_usize(predecessors.size(), u32::MAX);
        rt::check!(_cmp, v8_fatal, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed::<
                    Vector<SnapshotTableLogEntryObjectField>,
                    reverse_iterator<*mut SnapshotTableLogEntryObjectField>,
                    Vector<SnapshotTableLogEntryObjectField>,
                >(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_ptr::<SnapshotTableLogEntryObjectField>(begin, end) {
                    let entry = begin.deref() as *const SnapshotTableLogEntryObjectField;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut SnapshotTableLogEntryObjectField>::inc_3(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVectorValueNode::begin(&raw mut (*this).merging_entries),
            ZoneVectorValueNode::end(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyObjectField::with_entry(entry);
            let value = FieldValuesTrackerCreateSnapshotForClosure::call(
                merge_fun,
                key,
                vector_of_with_size::<*const *mut ValueNode, ConstVector<*mut ValueNode>>(
                    ZoneVector::<*mut ValueNode>::index(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::set_key(this, key, value);
        }
    }
}

impl SnapshotTable<ValueType> {
    #[inline]
    pub unsafe fn set_value_type(
        this: *mut Self,
        key: SnapshotTableKey<ValueType, NoKeyData>,
        new_value: ValueType,
    ) -> bool {
        if (*key.entry).value.eq(new_value) {
            return false;
        }
        ZoneVector::<SnapshotTableLogEntry<ValueType>>::push_back_move(
            &raw mut (*this).log,
            &mut SnapshotTableLogEntry::<ValueType, NoKeyData, SnapshotTableEntryNoKeyData<ValueType>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: std::marker::PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl<Value: Copy> SnapshotTable<Value> {
    #[inline]
    pub unsafe fn new_key_2<const N: usize>(this: *mut Self, initial_value: Value) -> SnapshotTableKey<Value, NoKeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableEntryNoKeyData<Value>,
            RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableEntryNoKeyData<Value>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntryNoKeyData<Value>>>,
            SnapshotTableEntryNoKeyData<Value>,
        >: rt::Destroy,
    {
        Self::new_key_with_initial_value::<N>(this, NoKeyData { _empty: 0 }, initial_value)
    }
}

pub const SNAPSHOT_TABLE_NO_MERGE_OFFSET: u32 = u32::MAX;

pub const SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR: u32 = u32::MAX;

impl<Value: Copy, KeyData: Copy> scope::New for MaybeSnapshot<Value, KeyData> {
    #[inline(always)]
    unsafe fn new() -> Self { MaybeSnapshot::<Value, KeyData>::new() }
}

pub trait Set_2<Value, KeyData>: Sized {
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        new_value: Value,
    ) -> bool;
}

pub trait Set<Value>: Sized {
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>,
        new_value: Value,
    ) -> bool;
}

#[cfg(feature = "unittests")]
impl Set_2<bool, TestBodyKeyData> for SnapshotTableKeyDataBool {
    #[inline(always)]
    unsafe fn set(this: *mut Self, key: SnapshotTableKeyKeyDataBool, new_value: bool) -> bool {
        SnapshotTableKeyDataBool::set_bool(this, key, new_value)
    }
}

impl Set<bool> for SnapshotTable<bool> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, key: SnapshotTableKey<bool, NoKeyData>, new_value: bool) -> bool {
        <SnapshotTable<bool>>::set_bool(this, key, new_value)
    }
}

#[cfg(feature = "unittests")]
impl Set<i32> for SnapshotTableNoKeyData {
    #[inline(always)]
    unsafe fn set(this: *mut Self, key: SnapshotTableKeyNoKeyData, new_value: i32) -> bool {
        SnapshotTableNoKeyData::set_i32(this, key, new_value)
    }
}

impl Set<MapMaskAndOr> for SnapshotTable<MapMaskAndOr> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, key: SnapshotTableKey<MapMaskAndOr, NoKeyData>, new_value: MapMaskAndOr) -> bool {
        <SnapshotTable<MapMaskAndOr>>::set_map_mask_and_or(this, key, new_value)
    }
}

impl<KeyData: Copy> Set_2<OpIndex, KeyData> for SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
    #[inline(always)]
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) -> bool {
        SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::set(this, key, new_value)
    }
}

impl Set_2<StoreObservability, MaybeRedundantStoresKeyData> for SnapshotTableMaybeRedundantStoresKeyData {
    #[inline(always)]
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKeyMaybeRedundantStoresKeyData,
        new_value: StoreObservability,
    ) -> bool {
        SnapshotTableMaybeRedundantStoresKeyData::set_store_observability(this, key, new_value)
    }
}

impl Set<Type> for SnapshotTable<Type> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, key: SnapshotTableKey<Type, NoKeyData>, new_value: Type) -> bool {
        <SnapshotTable<Type>>::set_type(this, key, new_value)
    }
}

impl Set<*mut ValueNode> for SnapshotTable<*mut ValueNode> {
    #[inline(always)]
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<*mut ValueNode, NoKeyData>,
        new_value: *mut ValueNode,
    ) -> bool {
        <SnapshotTable<*mut ValueNode>>::set_value_node(this, key, new_value)
    }
}

impl Set<ValueType> for SnapshotTable<ValueType> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, key: SnapshotTableKey<ValueType, NoKeyData>, new_value: ValueType) -> bool {
        <SnapshotTable<ValueType>>::set_value_type(this, key, new_value)
    }
}

pub trait RevertCurrentSnapshot<ChangeCallback>: Sized {
    unsafe fn revert_current_snapshot(this: *mut Self, change_callback: *const ChangeCallback);
}

impl<T: Copy, U: Copy, V: Copy> RevertCurrentSnapshot<ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<T, U, V>>
    for SnapshotTable<U, V, SnapshotTableEntry<U, V>>
where
    T: OnValueChange<U, V>,
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<T, U, V>,
    ) {
        SnapshotTable::<U, V, SnapshotTableEntry<U, V>>::revert_current_snapshot::<
            ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<T, U, V>,
        >(this, change_callback)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    RevertCurrentSnapshot<ChangeTrackingSnapshotTableStartNewSnapshotClosure<T, U, V, W>>
    for SnapshotTable<U, V, SnapshotTableEntry<U, V>>
where
    T: OnValueChange<U, V>,
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosure<T, U, V, W>,
    ) {
        SnapshotTable::<U, V, SnapshotTableEntry<U, V>>::revert_current_snapshot::<
            ChangeTrackingSnapshotTableStartNewSnapshotClosure<T, U, V, W>,
        >(this, change_callback)
    }
}

impl<Value: Copy> RevertCurrentSnapshot<NoChangeCallback>
    for SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(this: *mut Self, change_callback: *const NoChangeCallback) {
        SnapshotTable::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::revert_current_snapshot_no_change_callback(this, change_callback)
    }
}

#[cfg(feature = "unittests")]
impl RevertCurrentSnapshot<SnapshotTableTestChangeCallbackTestTestBodyClosure_2> for SnapshotTableNoKeyData {
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: *const SnapshotTableTestChangeCallbackTestTestBodyClosure_2,
    ) {
        SnapshotTableNoKeyData::revert_current_snapshot_test_body_closure::<
            SnapshotTableTestChangeCallbackTestTestBodyClosure_2,
        >(this, change_callback)
    }
}

#[cfg(feature = "unittests")]
impl RevertCurrentSnapshot<SnapshotTableTestChangeCallbackTestTestBodyClosure> for SnapshotTableNoKeyData {
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: *const SnapshotTableTestChangeCallbackTestTestBodyClosure,
    ) {
        SnapshotTableNoKeyData::revert_current_snapshot_test_body_closure::<
            SnapshotTableTestChangeCallbackTestTestBodyClosure,
        >(this, change_callback)
    }
}

impl RevertCurrentSnapshot<NoChangeCallback> for SnapshotTableObjectField {
    #[inline(always)]
    unsafe fn revert_current_snapshot(this: *mut Self, change_callback: *const NoChangeCallback) {
        SnapshotTableObjectField::revert_current_snapshot_value_node(this, change_callback)
    }
}

pub trait ReplaySnapshot<Value, KeyData, ChangeCallback>: Sized {
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
        change_callback: *const ChangeCallback,
    );
}

impl<T: Copy, U: Copy, V: Copy> ReplaySnapshot<T, U, ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<V, T, U>>
    for SnapshotTable<T, U, SnapshotTableEntry<T, U>>
where
    V: OnValueChange<T, U>,
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<T, U>,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<V, T, U>,
    ) {
        SnapshotTable::<T, U, SnapshotTableEntry<T, U>>::replay_snapshot::<
            ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<V, T, U>,
        >(this, snapshot, change_callback)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy>
    ReplaySnapshot<T, U, ChangeTrackingSnapshotTableStartNewSnapshotClosure<V, T, U, W>>
    for SnapshotTable<T, U, SnapshotTableEntry<T, U>>
where
    V: OnValueChange<T, U>,
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<T, U>,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosure<V, T, U, W>,
    ) {
        SnapshotTable::<T, U, SnapshotTableEntry<T, U>>::replay_snapshot::<
            ChangeTrackingSnapshotTableStartNewSnapshotClosure<V, T, U, W>,
        >(this, snapshot, change_callback)
    }
}

impl<Value: Copy> ReplaySnapshot<Value, NoKeyData, NoChangeCallback>
    for SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value>,
        change_callback: *const NoChangeCallback,
    ) {
        SnapshotTable::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::replay_snapshot_no_change_callback(
            this,
            snapshot,
            change_callback,
        )
    }
}

#[cfg(feature = "unittests")]
impl ReplaySnapshot<i32, NoKeyData, SnapshotTableTestChangeCallbackTestTestBodyClosure_2> for SnapshotTableNoKeyData {
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<i32>,
        change_callback: *const SnapshotTableTestChangeCallbackTestTestBodyClosure_2,
    ) {
        SnapshotTableNoKeyData::replay_snapshot_test_body_closure::<SnapshotTableTestChangeCallbackTestTestBodyClosure_2>(
            this,
            snapshot,
            change_callback,
        )
    }
}

#[cfg(feature = "unittests")]
impl ReplaySnapshot<i32, NoKeyData, SnapshotTableTestChangeCallbackTestTestBodyClosure> for SnapshotTableNoKeyData {
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<i32>,
        change_callback: *const SnapshotTableTestChangeCallbackTestTestBodyClosure,
    ) {
        SnapshotTableNoKeyData::replay_snapshot_test_body_closure::<SnapshotTableTestChangeCallbackTestTestBodyClosure>(
            this,
            snapshot,
            change_callback,
        )
    }
}

impl ReplaySnapshot<*mut ValueNode, ObjectField, NoChangeCallback> for SnapshotTableObjectField {
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
        change_callback: *const NoChangeCallback,
    ) {
        SnapshotTableObjectField::replay_snapshot_object_field(this, snapshot, change_callback)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableLogEntry<Value, KeyData = NoKeyData, T = SnapshotTableEntryNoKeyData<Value>> {
    pub table_entry: *mut T,
    pub old_value: Value,
    pub new_value: Value,
    pub _of: std::marker::PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableLogEntryKeyDataBool =
    SnapshotTableLogEntry<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SnapshotTableLogEntryTestBodyData = SnapshotTableLogEntry<
    i32,
    SnapshotTableTestKeyDataTestTestBodyData,
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

pub type SnapshotTableLogEntryNoKeyData = SnapshotTableLogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;

pub type SnapshotTableLogEntryKeyDataOpIndex =
    SnapshotTableLogEntry<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>;

pub type SnapshotTableLogEntryVariableData =
    SnapshotTableLogEntry<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>;

pub type SnapshotTableLogEntryKeyDataOpIndex_2 = SnapshotTableLogEntry<
    OpIndex,
    wasm_load_elimination_reducer::KeyData,
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

pub type SnapshotTableLogEntryMaybeRedundantStoresKeyData = SnapshotTableLogEntry<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type SnapshotTableLogEntryObjectField =
    SnapshotTableLogEntry<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableSnapshotData<Value, KeyData = NoKeyData> {
    pub parent: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
    pub _of: std::marker::PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableSnapshotData<Value, KeyData> {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: INVALID_OFFSET, _of: std::marker::PhantomData };
        this.depth = if !this.parent.is_null() { (*this.parent).depth.wrapping_add(1) } else { 0 };
        this
    }

    #[inline]
    pub unsafe fn common_ancestor(this: *mut Self, mut other: *mut Self) -> *mut Self {
        let mut self_ = this;
        while (*other).depth > (*self_).depth {
            other = (*other).parent;
        }
        while (*self_).depth > (*other).depth {
            self_ = (*self_).parent;
        }
        while other != self_ {
            self_ = (*self_).parent;
            other = (*other).parent;
        }
        self_
    }

    #[inline]
    pub unsafe fn seal(this: *mut Self, end: usize) { (*this).log_end = end; }

    #[inline]
    pub unsafe fn is_sealed(this: *const Self) -> bool { (*this).log_end != INVALID_OFFSET }
}

impl<Value: Copy, KeyData: Copy> address_region::New<*mut SnapshotTableSnapshotData<Value, KeyData>, usize>
    for SnapshotTableSnapshotData<Value, KeyData>
{
    #[inline(always)]
    unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        SnapshotTableSnapshotData::<Value, KeyData>::new(parent, log_begin)
    }
}

pub trait MergePredecessors<Value, KeyData, MergeFun, ChangeCallback, T>: Sized {
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: *const MergeFun,
        change_callback: *const ChangeCallback,
    );
}

impl<Value: Copy, KeyData: Copy, MergeFun: Copy, T: Copy>
    MergePredecessors<
        Value,
        KeyData,
        MergeFun,
        ChangeTrackingSnapshotTableStartNewSnapshotClosure<T, Value, KeyData, MergeFun>,
        (),
    > for SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
where
    ZoneVector<Value>: Insert<Value>,
    MergeFun: late_load_elimination_reducer::Call<Value, KeyData>,
    Self: Set_2<Value, KeyData>,
    T: OnValueChange<Value, KeyData>,
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: *const MergeFun,
        change_callback: *const ChangeTrackingSnapshotTableStartNewSnapshotClosure<T, Value, KeyData, MergeFun>,
    ) {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::merge_predecessors::<MergeFun, T>(
            this,
            predecessors,
            merge_fun,
            change_callback,
        )
    }
}

impl<Value: Copy, MergeFun: Copy, T: Copy> MergePredecessors<Value, NoKeyData, MergeFun, NoChangeCallback, T>
    for SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
where
    ZoneVector<Value>: Insert<Value>,
    MergeFun: Call_2<Value, T>,
    Self: Set<Value>,
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value>>,
        merge_fun: *const MergeFun,
        change_callback: *const NoChangeCallback,
    ) {
        SnapshotTable::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::merge_predecessors_snapshot_table_snapshot::<MergeFun, T>(this, predecessors, merge_fun, change_callback)
    }
}

#[cfg(feature = "unittests")]
impl
    MergePredecessors<
        i32,
        NoKeyData,
        SnapshotTableTestChangeCallbackTestTestBodyClosure_3,
        SnapshotTableTestChangeCallbackTestTestBodyClosure,
        (),
    > for SnapshotTableNoKeyData
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<i32>>,
        merge_fun: *const SnapshotTableTestChangeCallbackTestTestBodyClosure_3,
        change_callback: *const SnapshotTableTestChangeCallbackTestTestBodyClosure,
    ) {
        SnapshotTableNoKeyData::merge_predecessors_i32(this, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessors<*mut ValueNode, ObjectField, FieldValuesTrackerCreateSnapshotForClosure, NoChangeCallback, ()>
    for SnapshotTableObjectField
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: VectorSnapshotTableSnapshotConst_6,
        merge_fun: *const FieldValuesTrackerCreateSnapshotForClosure,
        change_callback: *const NoChangeCallback,
    ) {
        SnapshotTableObjectField::merge_predecessors_value_node(this, predecessors, merge_fun, change_callback)
    }
}

/// ChangeTrackingSnapshotTable extends SnapshotTable by automatically invoking
/// OnNewKey and OnValueChange on the subclass whenever the table state changes.
/// This makes it easy to maintain consistent additional tables for faster lookup
/// of the state of the snapshot table, similar to how secondary indices can
/// speed-up lookups in database tables.
/// For example usage, see TEST_F(SnapshotTableTest, ChangeTrackingSnapshotTable)
/// in test/unittests/compiler/turboshaft/snapshot-table-unittest.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable<Derived, Value, KeyData = VariableData> {
    pub base: SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableTestBodyTable = ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData>;

impl<Derived: Copy, Value: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, Value, KeyData> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut Zone)
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::construct(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            p1,
        );
    }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::destroy::<N, M>(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>)
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Derived: OnValueChange<Value, KeyData>,
    {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::start_new_snapshot::<
            ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<Derived, Value, KeyData>,
        >(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            predecessors,
            &ChangeTrackingSnapshotTableStartNewSnapshotClosure_2::<Derived, Value, KeyData> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<Value, KeyData>>,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Derived: OnValueChange<Value, KeyData>,
    {
        Self::start_new_snapshot(
            this,
            vector_of_initializer_list::<SnapshotTableSnapshot<Value, KeyData>>(predecessors),
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun<MergeFun: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: *const MergeFun,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Derived: OnValueChange<Value, KeyData>,
        ZoneVector<Value>: Insert<Value>,
        MergeFun: late_load_elimination_reducer::Call<Value, KeyData>,
        SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>: Set_2<Value, KeyData>,
    {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::start_new_snapshot_with_change_callback::<
            MergeFun,
            ChangeTrackingSnapshotTableStartNewSnapshotClosure<Derived, Value, KeyData, MergeFun>,
            (),
        >(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            predecessors,
            merge_fun,
            &ChangeTrackingSnapshotTableStartNewSnapshotClosure::<Derived, Value, KeyData, MergeFun> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
    }

    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        new_value: Value,
    ) where
        SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>: Set_2<Value, KeyData>,
        Derived: OnValueChange<Value, KeyData>,
    {
        let old_value = *SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::get_2(
            this as *const SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            key,
        );
        if <SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>> as Set_2<Value, KeyData>>::set(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            key,
            new_value,
        ) {
            <Derived as OnValueChange<Value, KeyData>>::on_value_change(
                this as *mut Derived,
                key,
                old_value,
                *SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::get_2(
                    this as *const SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
                    key,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn new_key<const N: usize>(
        this: *mut Self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableEntry<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableEntry<Value, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableEntry<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntry<Value, KeyData>>>,
            SnapshotTableEntry<Value, KeyData>,
        >: rt::Destroy,
    {
        let key = SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::new_key_with_initial_value::<N>(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            data,
            initial_value,
        );
        key
    }
}

pub type ChangeTrackingSnapshotTableMaybeRedundantStoresTable =
    ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData>;

pub type ChangeTrackingSnapshotTableMemoryContentTable =
    ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData>;

pub type ChangeTrackingSnapshotTableVariableTable =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<AssertTypesReducer>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_2 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<BlockInstrumentationReducer>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_3 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_4 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_5 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>,
    OpIndex,
>;

#[cfg(feature = "builtins")]
pub type ChangeTrackingSnapshotTableVariableTable_6 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<EmitProjectionReducerBytecodeHandlerReducer>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_7 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<EmitProjectionReducerGraphVisitorGraphVisitor>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_8 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<EmitProjectionReducerGraphVisitorReschedulingReducer>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_9 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_10 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_11 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<EmitProjectionReducerVariableReducer>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_12 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_13 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_14 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<IfElseCascadeToSwitchReducer>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_15 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
        >,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_16 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<LateEscapeAnalysisReducerStackBottom>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_17 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_18 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<
        LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_19 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<LoopOptimizationReducer>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_20 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<LoopPeelingReducerAssembler>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_21 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<LoopPeelingReducerStackBottom>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_22 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_23 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_24 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_25 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<MachineOptimizationReducerBranchEliminationReducer>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_26 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_27 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<MachineOptimizationReducerMemoryOptimizationReducer>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_28 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<MaglevAssertTypesReducer>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_29 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_30 = ChangeTrackingSnapshotTable<VariableReducerVariableTable<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_31 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_32 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<TypedOptimizationsReducer>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_33 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<WasmInJSInliningReducer>, OpIndex>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_34 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<
        WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_35 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_36 = ChangeTrackingSnapshotTable<
    VariableReducerVariableTable<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_37 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<WasmRevecReducer>, OpIndex>;

pub type ChangeTrackingSnapshotTableVariableTable_38 =
    ChangeTrackingSnapshotTable<VariableReducerVariableTable<WasmShuffleReducer>, OpIndex>;

pub type ChangeTrackingSnapshotTableWasmMemoryContentTable =
    ChangeTrackingSnapshotTable<WasmMemoryContentTable, OpIndex, wasm_load_elimination_reducer::KeyData>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<
    Derived,
    Value,
    KeyData = late_load_elimination_reducer::KeyData,
> {
    pub this_: *mut ChangeTrackingSnapshotTable<Derived, Value, KeyData>,
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy, Value: Copy, KeyData: Copy>
    ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<Derived, Value, KeyData>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        old_value: Value,
        new_value: Value,
    ) where
        Derived: OnValueChange<Value, KeyData>,
    {
        <Derived as OnValueChange<Value, KeyData>>::on_value_change(
            (*this).this_ as *mut Derived,
            key,
            old_value,
            new_value,
        );
    }
}

impl<Derived: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, OpIndex, KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_snapshot_table_snapshot(
        this: *mut Self,
        parent: SnapshotTableSnapshot<OpIndex, KeyData>,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, KeyData>>>,
            SnapshotTableSnapshotData<OpIndex, KeyData>,
        >: rt::Destroy,
        Derived: OnValueChange<OpIndex, KeyData>,
    {
        Self::start_new_snapshot_initializer_list(
            this,
            initializer_list::<SnapshotTableSnapshot<OpIndex, KeyData>> {
                __begin: &[parent] as *const [SnapshotTableSnapshot<OpIndex, KeyData>; 1]
                    as *const SnapshotTableSnapshot<OpIndex, KeyData>,
                __size: 1,
            },
        );
    }

    #[inline]
    pub unsafe fn set_no_notify(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) {
        SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::set(
            this as *mut SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
            key,
            new_value,
        );
    }

    #[inline]
    pub unsafe fn new_key_key_data(
        this: *mut Self,
        data: KeyData,
        initial_value: OpIndex,
    ) -> SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableEntry<OpIndex, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>,
            SplitBufferPtrRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableEntry<OpIndex, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntry<OpIndex, KeyData>>>,
            SnapshotTableEntry<OpIndex, KeyData>,
        >: rt::Destroy,
        Derived: OnNewKey<KeyData>,
    {
        let key =
            SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::new_key_with_initial_value::<8>(
                this as *mut SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
                data,
                initial_value,
            );
        <Derived as OnNewKey<KeyData>>::on_new_key(
            this as *mut Derived,
            key,
            *SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::get_2(
                this as *const SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
                key,
            ),
        );
        key
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTableStartNewSnapshotClosure<Derived, Value, KeyData, MergeFun> {
    pub this_: *mut ChangeTrackingSnapshotTable<Derived, Value, KeyData>,
    pub _of: std::marker::PhantomData<(Derived, MergeFun)>,
}

impl<Derived: Copy, Value: Copy, KeyData: Copy, MergeFun: Copy>
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<Derived, Value, KeyData, MergeFun>
{
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        old_value: Value,
        new_value: Value,
    ) where
        Derived: OnValueChange<Value, KeyData>,
    {
        <Derived as OnValueChange<Value, KeyData>>::on_value_change(
            (*this).this_ as *mut Derived,
            key,
            old_value,
            new_value,
        );
    }
}

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureWasmMemoryContentTable =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<
        WasmMemoryContentTable,
        OpIndex,
        wasm_load_elimination_reducer::KeyData,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureVariableTable =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<
        VariableReducerVariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
        OpIndex,
        VariableData,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyTable =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<TestBodyTable, bool, TestBodyKeyData>;

pub trait Call<Value, KeyData>: Sized {
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        old_value: Value,
        new_value: Value,
    );
}

impl<Value: Copy, KeyData: Copy, Derived: Copy> Call<Value, KeyData>
    for ChangeTrackingSnapshotTableStartNewSnapshotClosure_2<Derived, Value, KeyData>
where
    Derived: OnValueChange<Value, KeyData>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        old_value: Value,
        new_value: Value,
    ) {
        ChangeTrackingSnapshotTableStartNewSnapshotClosure_2::<Derived, Value, KeyData>::call(
            this, key, old_value, new_value,
        )
    }
}

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_44 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<WasmShuffleReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<WasmShuffleReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_3 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<WasmInJSInliningReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<WasmInJSInliningReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBeginBlockClosureWasmMemoryContentTable =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        WasmMemoryContentTable,
        OpIndex,
        wasm_load_elimination_reducer::KeyData,
        WasmLoadEliminationAnalyzerBeginBlockClosure<false>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBeginBlockClosureWasmMemoryContentTable_2 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        WasmMemoryContentTable,
        OpIndex,
        wasm_load_elimination_reducer::KeyData,
        WasmLoadEliminationAnalyzerBeginBlockClosure<true>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_13 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerValueNumberingReducer>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_27 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<MachineLoweringReducer<EmitProjectionReducerMachineLoweringReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_21 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerVariableReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_41 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<TypedOptimizationsReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<TypedOptimizationsReducer>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_15 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<
            LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
        >,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<
            LoadStoreSimplificationReducer<EmitProjectionReducerLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_36 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<WasmLoweringReducer<StringEscapeAnalysisReducer>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_43 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<StoreStoreEliminationReducer<EmitProjectionReducerStoreStoreEliminationReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_4 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTableGraphEmitter,
        OpIndex,
        VariableData,
        VariableReducerBindClosureGraphEmitter,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_42 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer, OpIndex, VariableData, VariableReducerBindClosureEmitProjectionReducerWasmCodeCoverageReducerLateLoadEliminationReducerBranchEliminationReducerMemoryOptimizationReducerMachineOptimizationReducerLateEscapeAnalysisReducer>;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_10 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<MaglevAssertTypesReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<MaglevAssertTypesReducer>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_2 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LoopPeelingReducerAssembler>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LoopPeelingReducerAssembler>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_18 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
            >,
        >,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducerInstructionSelectionNormalizationReducerGraphVisitor,
            >,
        >,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_35 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<SelectLoweringReducer<EmitProjectionReducerSelectLoweringReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_17 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LoopStackCheckElisionReducer<LateLoadEliminationReducerGraphEmitter>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_46 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LoopOptimizationReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LoopOptimizationReducer>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_12 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<DeadCodeEliminationReducer<EmitProjectionReducerDeadCodeEliminationReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_26 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LoopStackCheckElisionReducer<LoopUnrollingReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_22 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer, OpIndex, VariableData, VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerWasmLoweringReducer>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_38 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducerVariableReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducerVariableReducer>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_33 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LateLoadEliminationReducer_2<EmitProjectionReducerLateLoadEliminationReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_34 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducerDataViewLoweringReducerFastApiCallLoweringReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_25 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<MachineOptimizationReducerMemoryOptimizationReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<MachineOptimizationReducerMemoryOptimizationReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_29 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTable<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>, OpIndex, VariableData, VariableReducerBindClosure<SelectLoweringReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_23 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer, OpIndex, VariableData, VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer>;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_8 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer, OpIndex, VariableData, VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerInstructionSelectionNormalizationReducerLoadStoreSimplificationReducer>;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_14 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<AssertTypesReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<AssertTypesReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_39 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<WasmRevecReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<WasmRevecReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_28 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer, OpIndex, VariableData, VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerMachineOptimizationReducer>;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_30 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LoopPeelingReducerStackBottom>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LoopPeelingReducerStackBottom>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_31 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<WasmLoadEliminationReducer<WasmGCTypedOptimizationReducer>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_16 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<
            WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
        >,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<
            WasmLoadEliminationReducer<EmitProjectionReducerWasmLoadEliminationReducerGraphVisitor>,
        >,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_7 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<LateEscapeAnalysisReducerStackBottom>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<LateEscapeAnalysisReducerStackBottom>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_19 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<
            DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>,
        >,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<DuplicationOptimizationReducer<EmitProjectionReducerDuplicationOptimizationReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_32 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<IfElseCascadeToSwitchReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<IfElseCascadeToSwitchReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_5 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer, OpIndex, VariableData, VariableReducerBindClosureStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceValueNumberingReducerEmitProjectionReducerRequiredOptimizationReducer>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        TestBodyTable,
        bool,
        TestBodyKeyData,
        SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureTestBodyClosure_2 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        TestBodyTable,
        bool,
        TestBodyKeyData,
        SnapshotTableTestChangeTrackingSnapshotTableTestTestBodyClosure_2,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_9 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducer<ValueNumberingReducerSimplifiedOptimizationReducer>>,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_20 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<BlockInstrumentationReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<BlockInstrumentationReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_24 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<MachineOptimizationReducerBranchEliminationReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<MachineOptimizationReducerBranchEliminationReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_45 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducerGraphVisitorReschedulingReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducerGraphVisitorReschedulingReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBeginBlockClosureMemoryContentTable =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        MemoryContentTable,
        OpIndex,
        KeyData,
        LateLoadEliminationAnalyzerBeginBlockClosure<false>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBeginBlockClosureMemoryContentTable_2 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        MemoryContentTable,
        OpIndex,
        KeyData,
        LateLoadEliminationAnalyzerBeginBlockClosure<true>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_11 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducerGraphVisitorGraphVisitor>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducerGraphVisitorGraphVisitor>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_37 = ChangeTrackingSnapshotTableStartNewSnapshotClosure<VariableReducerVariableTableEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer, OpIndex, VariableData, VariableReducerBindClosureEmitProjectionReducerInstructionSelectionNormalizationReducerDuplicationOptimizationReducerLoadStoreSimplificationReducerGrowableStacksReducerStackCheckLoweringReducerDeadCodeEliminationReducer>;

#[cfg(feature = "builtins")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_6 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<EmitProjectionReducerBytecodeHandlerReducer>,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<EmitProjectionReducerBytecodeHandlerReducer>,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBeginBlockClosureMaybeRedundantStoresTable =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        MaybeRedundantStoresTable,
        StoreObservability,
        MaybeRedundantStoresKeyData,
        MaybeRedundantStoresTableBeginBlockClosure,
    >;

pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureSealClosure =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        MaybeRedundantStoresTable,
        StoreObservability,
        MaybeRedundantStoresKeyData,
        SealClosure,
    >;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableStartNewSnapshotClosureBindClosure_40 =
    ChangeTrackingSnapshotTableStartNewSnapshotClosure<
        VariableReducerVariableTable<
            BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>,
        >,
        OpIndex,
        VariableData,
        VariableReducerBindClosure<BranchEliminationReducer<EmitProjectionReducerBranchEliminationReducerGraphVisitor>>,
    >;

impl<Value: Copy, KeyData: Copy, Derived: Copy, MergeFun: Copy> Call<Value, KeyData>
    for ChangeTrackingSnapshotTableStartNewSnapshotClosure<Derived, Value, KeyData, MergeFun>
where
    Derived: OnValueChange<Value, KeyData>,
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        old_value: Value,
        new_value: Value,
    ) {
        ChangeTrackingSnapshotTableStartNewSnapshotClosure::<Derived, Value, KeyData, MergeFun>::call(
            this, key, old_value, new_value,
        )
    }
}
