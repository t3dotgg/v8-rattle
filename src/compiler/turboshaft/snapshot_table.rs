// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::include::v8_maybe;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::ne;
use crate::lib::memory::{ConstructAtChunkSourceChunk, __allocator_destructor, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferRecyclingZoneAllocator};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::check_le_2;
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::vector::{Vector, vector_of_initializer_list, vector_of_with_size};
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceSimplifiedOptimizationReducer, AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::dead_code_elimination_reducer::DeadCodeEliminationReducer;
use crate::src::compiler::turboshaft::growable_stacks_reducer::GrowableStacksReducer;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::instruction_selection_normalization_reducer::InstructionSelectionNormalizationReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    KeyData, LateLoadEliminationReducerMachineOptimizationReducer, MapMaskAndOr, MemoryContentTable,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{LoopStackCheckElisionReducer, LoopUnrollingReducer};
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::snapshot_table_opindex::Set;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    MaybeRedundantStoresKeyData, MaybeRedundantStoresTable, StoreObservability,
};
use crate::src::compiler::turboshaft::types::{Type, eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableTable;
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmMemoryContentTable;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::src::zone::zone_containers::{CopyingOverwrite, ZoneDeque, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerGraphVisitor,
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor, AssemblerOpInterfaceDuplicationOptimizationReducer,
    AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor,
    AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor,
    AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor, AssemblerOpInterfaceMachineLoweringReducer,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, AssemblerOpInterfaceSelectLoweringReducer,
    AssemblerOpInterfaceStoreStoreEliminationReducer, AssemblerOpInterfaceValueNumberingReducer,
    AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::turboshaft::snapshot_table_unittest::{
    SnapshotTableTestKeyDataTestTestBodyData, TestBodyKeyData, TestBodyTable,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::duplication_optimization_reducer::DuplicationOptimizationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::select_lowering_reducer::SelectLoweringReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreStoreEliminationReducer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::wasm_load_elimination_reducer::WasmLoadEliminationReducer;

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

rt::derives!([Value: Copy, KeyData: Copy] SnapshotTableEntry<Value, KeyData>, base: KeyData);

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
    pub entry: Ptr<T>,
    pub _of: PhantomData<(Value, KeyData)>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableKeyBool = SnapshotTableKey<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type SnapshotTableKeyI32 = SnapshotTableKey<
    i32,
    SnapshotTableTestKeyDataTestTestBodyData,
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

pub type SnapshotTableKeyOpIndex = SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>;

pub type Variable = SnapshotTableKey<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>;

pub type SnapshotTableKeyOpIndex_2 = SnapshotTableKey<
    OpIndex,
    wasm_load_elimination_reducer::KeyData,
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

pub type SnapshotTableKeyStoreObservability = SnapshotTableKey<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type Key = SnapshotTableKey<Ptr<ValueNode>, ObjectField, SnapshotTableEntry<Ptr<ValueNode>, ObjectField>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTableKey<Value, KeyData, T> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn new() -> Self { Self { entry: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_entry(entry: Ptr<T>) -> Self { Self { entry, _of: PhantomData } }
}

impl<Value: Copy, KeyData: Copy> SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>> {
    #[inline]
    pub unsafe fn data(&self) -> Ptr<KeyData> { self.entry.cast() }

    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry.is_null() }
}

impl<Value: Copy, KeyData: Copy, T: Copy> v8_maybe::New for SnapshotTableKey<Value, KeyData, T> {
    #[inline(always)]
    unsafe fn new() -> Self { SnapshotTableKey::<Value, KeyData, T>::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTable<Value, KeyData = NoKeyData, T = SnapshotTableEntryNoKeyData<Value>> {
    pub zone: Ptr<Zone>,
    pub table: ZoneDeque<T>,
    pub snapshots: ZoneDeque<SnapshotTableSnapshotData<Value, KeyData>>,
    /// While logically each snapshot has its own log, we allocate the memory as a
    /// single global log with each snapshot pointing to a section of it to reduce
    /// the number of allocations.
    pub log: ZoneVector<LogEntry<Value, KeyData, T>>,
    pub root_snapshot: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    pub current_snapshot: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    /// The following members are only used temporarily during a merge operation
    /// or when creating a new snapshot.
    /// They are declared here to recycle the memory, avoiding repeated
    /// Zone-allocation.
    pub merging_entries: ZoneVector<Ptr<T>>,
    pub merge_values: ZoneVector<Value>,
    pub path: ZoneVector<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
    pub _of: PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableBool = SnapshotTable<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTable<Value, KeyData, T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) {
        self.snapshots.destroy::<16, 16>();
        self.table.destroy::<N, M>();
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
    pub unsafe fn start_new_snapshot(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    ) where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<Value, KeyData, T> + ReplaySnapshot<Value, KeyData, T>,
    {
        // DCHECK(current_snapshot->is_sealed());
        self.move_to_new_snapshot(predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_no_change_callback(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: Ptr<NoChangeCallback>,
    ) where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        // DCHECK(current_snapshot->is_sealed());
        self.move_to_new_snapshot_no_change_callback(predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list(
        &self,
        predecessors: initializer_list<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: Ptr<NoChangeCallback>,
    ) where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        self.start_new_snapshot_no_change_callback(vector_of_initializer_list(predecessors), change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_snapshot_table_snapshot(
        &self,
        parent: SnapshotTableSnapshot<Value, KeyData>,
        change_callback: Ptr<NoChangeCallback>,
    ) where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        self.start_new_snapshot_initializer_list(initializer_list::of(&[parent]), change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_closure<U: Copy>(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, Vector<Value>) -> U + Copy,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    ) where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<Value, KeyData, T>
            + ReplaySnapshot<Value, KeyData, T>
            + MergePredecessors<Value, KeyData, T, U>,
    {
        self.start_new_snapshot(predecessors, change_callback);
        <Self as MergePredecessors<Value, KeyData, T, U>>::merge_predecessors(
            self,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_closure_no_change_callback(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, Vector<Value>) -> Value + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback
            + ReplaySnapshotNoChangeCallback<Value, KeyData>
            + MergePredecessorsNoChangeCallback<Value, KeyData, T>,
    {
        self.start_new_snapshot_no_change_callback(predecessors, change_callback);
        <Self as MergePredecessorsNoChangeCallback<Value, KeyData, T>>::merge_predecessors(
            self,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>)
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        self.m().zone = zone;
        self.m().table = ZoneDeque::<T>::new(self.zone);
        self.m().snapshots = ZoneDeque::<SnapshotTableSnapshotData<Value, KeyData>>::new(self.zone);
        self.m().log = ZoneVector::<LogEntry<Value, KeyData, T>>::new(self.zone);
        self.m().merging_entries = ZoneVector::<Ptr<T>>::new(self.zone);
        self.m().merge_values = ZoneVector::<Value>::new(self.zone);
        self.m().path = ZoneVector::<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>::new(self.zone);
        self.m().root_snapshot = self.new_snapshot(Ptr::null());
        self.root_snapshot.seal(0);
        self.m().current_snapshot = self.root_snapshot;
    }

    /// The initial value is independent of the snapshot mechanism. Creating a key
    /// with a certain initial value later has the same effect as creating the key
    /// before all modifications to the table.
    /// Keys have identity, and the data embedded in the key is mutable.
    #[inline]
    pub unsafe fn new_key_with_initial_value_2<const N: usize>(
        &self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, T>
    where
        SplitBufferConstructTransaction<
            Ptr<T>,
            RecyclingZoneAllocator<Ptr<T>>,
            SplitBufferRecyclingZoneAllocator<Ptr<T>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<T>, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::with_entry(self.table.emplace_back_snapshot_table_entry::<N>(Ptr::to(&mut <T as New<
            Value,
            KeyData,
        >>::new(
            initial_value,
            data,
        ))))
    }

    #[inline]
    pub unsafe fn new_key_with_initial_value<const N: usize>(
        &self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, T>
    where
        SplitBufferConstructTransaction<
            Ptr<T>,
            RecyclingZoneAllocator<Ptr<T>>,
            SplitBufferRecyclingZoneAllocator<Ptr<T>>,
        >: rt::Destroy,
        unique_ptr_2<Ptr<T>, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
        Ptr<T>: ConstructAtChunkSourceChunk<Ptr<T>, T, 0, 0, false>,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::with_entry(self.table.emplace_back_snapshot_table_entry_2::<N>(Ptr::to(&mut <T as New<
            Value,
            KeyData,
        >>::new(
            initial_value,
            data,
        ))))
    }

    /// Returns true if {current_snapshot} is sealed.
    #[inline]
    pub unsafe fn is_sealed(&self) -> bool { self.current_snapshot.is_sealed() }

    #[inline]
    pub unsafe fn new_snapshot(
        &self,
        mut parent: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    ) -> Ptr<SnapshotTableSnapshotData<Value, KeyData>>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        self.snapshots.emplace_back(parent.p(), Ptr::to(&mut self.log.size()))
    }

    #[inline]
    pub unsafe fn log_entries(
        &self,
        s: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    ) -> Vector<LogEntry<Value, KeyData, T>> {
        vector_of_with_size(self.log.index_mut(s.log_begin), s.log_end.wrapping_sub(s.log_begin))
    }

    pub unsafe fn move_to_new_snapshot(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    ) -> Ptr<SnapshotTableSnapshotData<Value, KeyData>>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<Value, KeyData, T> + ReplaySnapshot<Value, KeyData, T>,
    {
        // DCHECK_WITH_MSG(current_snapshot->is_sealed(), "A new Snapshot was opened before the previous Snapshot was
        //     sealed");
        let mut common_ancestor: Ptr<SnapshotTableSnapshotData<Value, KeyData>>;
        if predecessors.empty() {
            common_ancestor = self.root_snapshot;
        } else {
            common_ancestor = predecessors.front().data;
            let range = predecessors.sub_vector_from(1);
            for s in rt::values(range.begin(), range.end()) {
                common_ancestor = common_ancestor.common_ancestor(s.data);
            }
        }
        let go_back_to = common_ancestor.common_ancestor(self.current_snapshot);
        while self.current_snapshot != go_back_to {
            <Self as RevertCurrentSnapshot<Value, KeyData, T>>::revert_current_snapshot(self, change_callback);
        }
        // Replay to common_ancestor.
        self.path.clear();
        let mut s = common_ancestor;
        while s != go_back_to {
            self.path.push_back_copy(s.p());
            s = s.parent;
        }
        let range = reversed(self.path.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let mut s = *begin.deref();
            <Self as ReplaySnapshot<Value, KeyData, T>>::replay_snapshot(self, s, change_callback);
            begin.inc();
        }
        // DCHECK_EQ(current_snapshot, common_ancestor);
        let new_snapshot = self.new_snapshot(common_ancestor);
        self.m().current_snapshot = new_snapshot;
        new_snapshot
    }

    pub unsafe fn move_to_new_snapshot_no_change_callback(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: Ptr<NoChangeCallback>,
    ) -> Ptr<SnapshotTableSnapshotData<Value, KeyData>>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        // DCHECK_WITH_MSG(current_snapshot->is_sealed(), "A new Snapshot was opened before the previous Snapshot was
        //     sealed");
        let mut common_ancestor: Ptr<SnapshotTableSnapshotData<Value, KeyData>>;
        if predecessors.empty() {
            common_ancestor = self.root_snapshot;
        } else {
            common_ancestor = predecessors.front().data;
            let range = predecessors.sub_vector_from(1);
            for s in rt::values(range.begin(), range.end()) {
                common_ancestor = common_ancestor.common_ancestor(s.data);
            }
        }
        let go_back_to = common_ancestor.common_ancestor(self.current_snapshot);
        while self.current_snapshot != go_back_to {
            <Self as RevertCurrentSnapshotNoChangeCallback>::revert_current_snapshot(self, change_callback);
        }
        // Replay to common_ancestor.
        self.path.clear();
        let mut s = common_ancestor;
        while s != go_back_to {
            self.path.push_back_copy(s.p());
            s = s.parent;
        }
        let range = reversed(self.path.p());
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let mut s = *begin.deref();
            <Self as ReplaySnapshotNoChangeCallback<Value, KeyData>>::replay_snapshot(self, s, change_callback);
            begin.inc();
        }
        // DCHECK_EQ(current_snapshot, common_ancestor);
        let new_snapshot = self.new_snapshot(common_ancestor);
        self.m().current_snapshot = new_snapshot;
        new_snapshot
    }
}

#[cfg(feature = "unittests")]
pub type SnapshotTableI32 = SnapshotTable<
    i32,
    SnapshotTableTestKeyDataTestTestBodyData,
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

pub type SnapshotTableOpIndexKeyData = SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>;

pub type SnapshotTableOpIndexVariableData =
    SnapshotTable<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>;

pub type SnapshotTableOpIndexKeyData_2 = SnapshotTable<
    OpIndex,
    wasm_load_elimination_reducer::KeyData,
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

pub type SnapshotTableStoreObservability = SnapshotTable<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type FieldValuesTable = SnapshotTable<Ptr<ValueNode>, ObjectField, SnapshotTableEntry<Ptr<ValueNode>, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableSnapshot<Value, KeyData = NoKeyData> {
    pub data: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    pub _of: PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn new(data: Ptr<SnapshotTableSnapshotData<Value, KeyData>>) -> Self { Self { data, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_ptr(data: Ptr<SnapshotTableSnapshotData<Value, KeyData>>) -> Self {
        Self { data, _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeSnapshot<Value, KeyData = NoKeyData> {
    pub data: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    pub _of: PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> MaybeSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data.is_null() }

    #[inline]
    // DCHECK(has_value());
    pub unsafe fn value(self) -> SnapshotTableSnapshot<Value, KeyData> { SnapshotTableSnapshot::from_ptr(self.data) }

    #[inline]
    pub unsafe fn new() -> Self { Self { data: Ptr::null(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_snapshot(snapshot: SnapshotTableSnapshot<Value, KeyData>) -> Self {
        Self { data: snapshot.data, _of: PhantomData }
    }
}

impl MaybeSnapshot<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn set(&self, snapshot: SnapshotTableSnapshot<Ptr<ValueNode>>) { self.m().data = snapshot.data; }
}

pub const INVALID_OFFSET: usize = usize::MAX;

impl SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_closure(
        &self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, Vector<i32>) -> i32 + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        self.start_new_snapshot_closure_no_change_callback(
            vector_of_initializer_list(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry(entry.table_entry),
                entry.new_value,
                entry.old_value,
            );
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<i32>>,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry(entry.table_entry),
                entry.old_value,
                entry.new_value,
            );
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, Vector<i32>) -> i32 + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry(entry);
            let value: i32 = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

impl<Value: Copy, KeyData: Copy> SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>> {
    #[inline]
    pub unsafe fn seal(&self) -> SnapshotTableSnapshot<Value, KeyData> {
        self.current_snapshot.seal(self.log.size());
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            entry.m().last_merged_predecessor = SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR;
            entry.m().merge_offset = SNAPSHOT_TABLE_NO_MERGE_OFFSET;
        }
        self.merge_values.clear();
        self.merging_entries.clear();
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if self.current_snapshot.log_begin == self.current_snapshot.log_end {
            let parent = self.current_snapshot.parent;
            // DCHECK_EQ(current_snapshot, &snapshots.back());
            self.snapshots.pop_back::<16>();
            self.m().current_snapshot = parent;
            return SnapshotTableSnapshot::new(parent);
        }
        SnapshotTableSnapshot::new(self.current_snapshot)
    }

    #[inline]
    pub unsafe fn get(&self, key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>) -> Ptr<Value> {
        key.entry.value.p()
    }

    /// Returns the value associated to {key} in its {predecessor_index}th
    /// predecessor (where "predecessor" refers to the predecessors that were
    /// passed to StartNewSnapshot when creating the current snapshot).
    /// This function should only be used if the snapshot was started with a merge
    /// function.
    /// If {key} wasn't merged but was Set in the current snapshot, then
    /// the newly set value will be returned rather than the predecessor value.
    #[inline]
    pub unsafe fn get_predecessor_value(
        &self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        predecessor_index: i32,
    ) -> Ptr<Value> {
        // DCHECK(!current_snapshot->is_sealed());
        // DCHECK(snapshot_was_created_with_merge);
        if key.entry.merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            return self.get(key);
        }
        self.merge_values.index_mut(key.entry.merge_offset.wrapping_add(predecessor_index as u32) as usize)
    }

    pub unsafe fn record_merge_value(
        &self,
        entry: Ptr<SnapshotTableEntry<Value, KeyData>>,
        value: Ptr<Value>,
        predecessor_index: u32,
        predecessor_count: u32,
    ) where
        ZoneVector<Value>: CopyingOverwrite<Value>,
    {
        if predecessor_index == entry.last_merged_predecessor {
            // DCHECK_NE(entry.merge_offset, kNoMergeOffset);
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if entry.merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            // DCHECK_EQ(entry.last_merged_predecessor, kNoMergedPredecessor);
            check_le_2!(
                self.merge_values.size().wrapping_add(predecessor_count as usize),
                u32::MAX,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            entry.m().merge_offset = self.merge_values.size() as u32;
            self.merging_entries.push_back(Ptr::to(&mut { entry }));
            self.merge_values.insert_ptr(self.merge_values.end_mut(), predecessor_count as usize, entry.value.p());
        }
        *self.merge_values.index_mut(entry.merge_offset.wrapping_add(predecessor_index) as usize).m() = *value;
        entry.m().last_merged_predecessor = predecessor_index;
    }
}

impl<Value: Copy> SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>> {
    #[inline]
    pub unsafe fn seal(&self) -> SnapshotTableSnapshot<Value> {
        self.current_snapshot.seal(self.log.size());
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            entry.m().last_merged_predecessor = SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR;
            entry.m().merge_offset = SNAPSHOT_TABLE_NO_MERGE_OFFSET;
        }
        self.merge_values.clear();
        self.merging_entries.clear();
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if self.current_snapshot.log_begin == self.current_snapshot.log_end {
            let parent = self.current_snapshot.parent;
            // DCHECK_EQ(current_snapshot, &snapshots.back());
            self.snapshots.pop_back::<16>();
            self.m().current_snapshot = parent;
            return SnapshotTableSnapshot::new(parent);
        }
        SnapshotTableSnapshot::new(self.current_snapshot)
    }

    #[inline]
    pub unsafe fn get(
        &self,
        key: SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>,
    ) -> Ptr<Value> {
        key.entry.value.p()
    }

    #[inline]
    pub unsafe fn get_predecessor_value(
        &self,
        key: SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>,
        predecessor_index: i32,
    ) -> Ptr<Value> {
        // DCHECK(!current_snapshot->is_sealed());
        // DCHECK(snapshot_was_created_with_merge);
        if key.entry.merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            return self.get(key);
        }
        self.merge_values.index_mut(key.entry.merge_offset.wrapping_add(predecessor_index as u32) as usize)
    }

    #[inline]
    pub unsafe fn new_key<const N: usize>(
        &self,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableEntryNoKeyData<Value>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableEntryNoKeyData<Value>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableEntryNoKeyData<Value>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableEntryNoKeyData<Value>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntryNoKeyData<Value>>>,
            SnapshotTableEntryNoKeyData<Value>,
        >: rt::Destroy,
    {
        self.new_key_with_initial_value_2::<N>(NoKeyData { _empty: 0 }, initial_value)
    }

    #[inline]
    pub unsafe fn revert_current_snapshot_no_change_callback(&self, change_callback: Ptr<NoChangeCallback>) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot_no_change_callback(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<Value>>,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    pub unsafe fn record_merge_value(
        &self,
        entry: Ptr<SnapshotTableEntryNoKeyData<Value>>,
        value: Ptr<Value>,
        predecessor_index: u32,
        predecessor_count: u32,
    ) where
        ZoneVector<Value>: CopyingOverwrite<Value>,
    {
        if predecessor_index == entry.last_merged_predecessor {
            // DCHECK_NE(entry.merge_offset, kNoMergeOffset);
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if entry.merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            // DCHECK_EQ(entry.last_merged_predecessor, kNoMergedPredecessor);
            check_le_2!(
                self.merge_values.size().wrapping_add(predecessor_count as usize),
                u32::MAX,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            entry.m().merge_offset = self.merge_values.size() as u32;
            self.merging_entries.push_back(Ptr::to(&mut { entry }));
            self.merge_values.insert_ptr(self.merge_values.end_mut(), predecessor_count as usize, entry.value.p());
        }
        *self.merge_values.index_mut(entry.merge_offset.wrapping_add(predecessor_index) as usize).m() = *value;
        entry.m().last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable<bool> {
    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKey<bool, NoKeyData>, new_value: bool) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value == new_value {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<bool, NoKeyData, SnapshotTableEntryNoKeyData<bool>> {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }
}

impl SnapshotTable<Ptr<ValueNode>> {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKey<Ptr<ValueNode>, NoKeyData>, new_value: Ptr<ValueNode>) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value == new_value {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<
            Ptr<ValueNode>,
            NoKeyData,
            SnapshotTableEntryNoKeyData<Ptr<ValueNode>>,
        > {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }
}

impl SnapshotTable<MapMaskAndOr> {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKey<MapMaskAndOr, NoKeyData>, new_value: MapMaskAndOr) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value.eq(new_value) {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<
            MapMaskAndOr,
            NoKeyData,
            SnapshotTableEntryNoKeyData<MapMaskAndOr>,
        > {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }
}

impl<KeyData: Copy> SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
    #[inline]
    pub unsafe fn set(
        &self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value.eq(new_value) {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }
}

impl SnapshotTableStoreObservability {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKeyStoreObservability, new_value: StoreObservability) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value == new_value {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntryStoreObservability {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }
}

impl SnapshotTable<Type> {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKey<Type, NoKeyData>, new_value: Type) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if eq(key.entry.value.p(), new_value.p()) {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<Type, NoKeyData, SnapshotTableEntryNoKeyData<Type>> {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn set(&self, key: Key, new_value: Ptr<ValueNode>) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value == new_value {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntryValueNode {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }

    #[inline]
    pub unsafe fn revert_current_snapshot(&self, change_callback: Ptr<NoChangeCallback>) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<Ptr<ValueNode>, ObjectField>>,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>,
        merge_fun: impl Fn(Key, Vector<Ptr<ValueNode>>) -> Ptr<ValueNode> + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = Key::with_entry(entry);
            let value: Ptr<ValueNode> = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

impl SnapshotTable<ValueType> {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKey<ValueType, NoKeyData>, new_value: ValueType) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if key.entry.value.eq(new_value) {
            return false;
        }
        self.log.push_back(Ptr::to(&mut LogEntry::<ValueType, NoKeyData, SnapshotTableEntryNoKeyData<ValueType>> {
            table_entry: key.entry,
            old_value: key.entry.value,
            new_value,
            _of: PhantomData,
        }));
        key.entry.m().value = new_value;
        true
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<ValueType>>,
        merge_fun: impl Fn(SnapshotTableKey<ValueType, NoKeyData>, Vector<ValueType>) -> ValueType + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = <SnapshotTableKey<ValueType, NoKeyData>>::with_entry(entry);
            let value: ValueType = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

impl<Value: Copy> SnapshotTable<Value> {
    #[inline]
    pub unsafe fn new_key_2<const N: usize>(&self, initial_value: Value) -> SnapshotTableKey<Value, NoKeyData>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableEntryNoKeyData<Value>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableEntryNoKeyData<Value>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableEntryNoKeyData<Value>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableEntryNoKeyData<Value>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntryNoKeyData<Value>>>,
            SnapshotTableEntryNoKeyData<Value>,
        >: rt::Destroy,
    {
        self.new_key_with_initial_value::<N>(NoKeyData { _empty: 0 }, initial_value)
    }
}

#[cfg(feature = "unittests")]
impl SnapshotTableBool {
    #[inline]
    pub unsafe fn revert_current_snapshot(&self, change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(SnapshotTableKeyBool::with_entry(entry.table_entry), entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<bool, TestBodyKeyData>>,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(SnapshotTableKeyBool::with_entry(entry.table_entry), entry.old_value, entry.new_value);
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }
}

impl SnapshotTableOpIndexKeyData {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(SnapshotTableKeyOpIndex::with_entry(entry.table_entry), entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<OpIndex, KeyData>>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(SnapshotTableKeyOpIndex::with_entry(entry.table_entry), entry.old_value, entry.new_value);
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex, Vector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKeyOpIndex::with_entry(entry);
            let value: OpIndex = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }
}

impl SnapshotTableOpIndexVariableData {
    #[inline]
    pub unsafe fn revert_current_snapshot(&self, change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(Variable::with_entry(entry.table_entry), entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<OpIndex, VariableData>>,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(Variable::with_entry(entry.table_entry), entry.old_value, entry.new_value);
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, VariableData>>,
        merge_fun: impl Fn(Variable, Vector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = Variable::with_entry(entry);
            let value: OpIndex = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }
}

impl SnapshotTableOpIndexKeyData_2 {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(SnapshotTableKeyOpIndex_2::with_entry(entry.table_entry), entry.new_value, entry.old_value);
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(SnapshotTableKeyOpIndex_2::with_entry(entry.table_entry), entry.old_value, entry.new_value);
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex_2, Vector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKeyOpIndex_2::with_entry(entry);
            let value: OpIndex = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }
}

impl SnapshotTableStoreObservability {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = self.log_entries(self.current_snapshot);
        let range = reversed(log_entries);
        let begin = range.begin_2();
        let end = range.end_2();
        while ne(begin, end) {
            let entry = begin.deref();
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyStoreObservability::with_entry(entry.table_entry),
                entry.new_value,
                entry.old_value,
            );
            entry.table_entry.m().value = entry.old_value;
            begin.inc();
        }
        self.m().current_snapshot = self.current_snapshot.parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = self.log_entries(snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyStoreObservability::with_entry(entry.table_entry),
                entry.old_value,
                entry.new_value,
            );
            entry.table_entry.m().value = entry.new_value;
        }
        self.m().current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyStoreObservability, Vector<StoreObservability>) -> StoreObservability + Copy,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = SnapshotTableKeyStoreObservability::with_entry(entry);
            let value: StoreObservability = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = entry.value;
            if self.set(key, value) {
                change_callback(key, old_value, entry.value);
            }
        }
    }
}

pub const SNAPSHOT_TABLE_NO_MERGE_OFFSET: u32 = u32::MAX;

pub const SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR: u32 = u32::MAX;

impl<Value: Copy, KeyData: Copy> v8_maybe::New for MaybeSnapshot<Value, KeyData> {
    #[inline(always)]
    unsafe fn new() -> Self { MaybeSnapshot::<Value, KeyData>::new() }
}

pub trait MergePredecessors<Value, KeyData, T, U>: Sized {
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, Vector<Value>) -> U + Copy,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    );
}

pub trait MergePredecessorsNoChangeCallback<Value, KeyData, T>: Sized {
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, Vector<Value>) -> Value + Copy,
        change_callback: Ptr<NoChangeCallback>,
    );
}

rt::forward!(SnapshotTable<bool> as Set<bool>: set(&self, key: SnapshotTableKey<bool, NoKeyData>, new_value: bool) -> bool = Self::set);
rt::forward!(SnapshotTable<MapMaskAndOr> as Set<MapMaskAndOr>: set(&self, key: SnapshotTableKey<MapMaskAndOr, NoKeyData>, new_value: MapMaskAndOr) -> bool = Self::set);
rt::forward!(SnapshotTable<ValueType> as Set<ValueType>: set(&self, key: SnapshotTableKey<ValueType, NoKeyData>, new_value: ValueType) -> bool = Self::set);

pub trait New<Value, KeyData>: Sized {
    unsafe fn new(value: Value, data: KeyData) -> Self;
}

#[cfg(feature = "unittests")]
impl RevertCurrentSnapshot<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>> for SnapshotTableBool {
    #[inline(always)]
    unsafe fn revert_current_snapshot(&self, change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy) {
        SnapshotTableBool::revert_current_snapshot(self, change_callback)
    }
}

impl<Value: Copy> RevertCurrentSnapshotNoChangeCallback
    for SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(&self, change_callback: Ptr<NoChangeCallback>) {
        SnapshotTable::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::revert_current_snapshot_no_change_callback(self, change_callback)
    }
}

impl RevertCurrentSnapshot<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
    for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::revert_current_snapshot(
            self,
            change_callback,
        )
    }
}

impl RevertCurrentSnapshot<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> for SnapshotTableOpIndexKeyData {
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData::revert_current_snapshot(self, change_callback)
    }
}

impl RevertCurrentSnapshot<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>
    for SnapshotTableOpIndexVariableData
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(&self, change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy) {
        SnapshotTableOpIndexVariableData::revert_current_snapshot(self, change_callback)
    }
}

impl
    RevertCurrentSnapshot<
        OpIndex,
        wasm_load_elimination_reducer::KeyData,
        SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    > for SnapshotTableOpIndexKeyData_2
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::revert_current_snapshot(self, change_callback)
    }
}

impl
    RevertCurrentSnapshot<
        StoreObservability,
        MaybeRedundantStoresKeyData,
        SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    > for SnapshotTableStoreObservability
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        SnapshotTableStoreObservability::revert_current_snapshot(self, change_callback)
    }
}

rt::forward!(FieldValuesTable as RevertCurrentSnapshotNoChangeCallback: revert_current_snapshot(&self, change_callback: Ptr<NoChangeCallback>) = Self::revert_current_snapshot);

#[cfg(feature = "unittests")]
impl ReplaySnapshot<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>> for SnapshotTableBool {
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<bool, TestBodyKeyData>>,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        SnapshotTableBool::replay_snapshot(self, snapshot, change_callback)
    }
}

impl<Value: Copy> ReplaySnapshotNoChangeCallback<Value, NoKeyData>
    for SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<Value>>,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        SnapshotTable::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::replay_snapshot_no_change_callback(
            self,
            snapshot,
            change_callback,
        )
    }
}

impl ReplaySnapshot<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
    for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<i32>>,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::replay_snapshot(
            self,
            snapshot,
            change_callback,
        )
    }
}

impl ReplaySnapshot<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> for SnapshotTableOpIndexKeyData {
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<OpIndex, KeyData>>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData::replay_snapshot(self, snapshot, change_callback)
    }
}

impl ReplaySnapshot<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>
    for SnapshotTableOpIndexVariableData
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<OpIndex, VariableData>>,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexVariableData::replay_snapshot(self, snapshot, change_callback)
    }
}

impl
    ReplaySnapshot<
        OpIndex,
        wasm_load_elimination_reducer::KeyData,
        SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
    > for SnapshotTableOpIndexKeyData_2
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::replay_snapshot(self, snapshot, change_callback)
    }
}

impl
    ReplaySnapshot<
        StoreObservability,
        MaybeRedundantStoresKeyData,
        SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
    > for SnapshotTableStoreObservability
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>>,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        SnapshotTableStoreObservability::replay_snapshot(self, snapshot, change_callback)
    }
}

rt::forward!(FieldValuesTable as ReplaySnapshotNoChangeCallback<Ptr<ValueNode>, ObjectField>: replay_snapshot(&self, snapshot: Ptr<SnapshotTableSnapshotData<Ptr<ValueNode>, ObjectField>>, change_callback: Ptr<NoChangeCallback>) = Self::replay_snapshot);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEntry<Value, KeyData = NoKeyData, T = SnapshotTableEntryNoKeyData<Value>> {
    pub table_entry: Ptr<T>,
    pub old_value: Value,
    pub new_value: Value,
    pub _of: PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type LogEntryBool = LogEntry<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

#[cfg(feature = "unittests")]
pub type LogEntryI32 = LogEntry<
    i32,
    SnapshotTableTestKeyDataTestTestBodyData,
    SnapshotTableEntry<i32, SnapshotTableTestKeyDataTestTestBodyData>,
>;

pub type LogEntryOpIndexKeyData = LogEntry<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>;

pub type LogEntryOpIndexVariableData = LogEntry<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>;

pub type LogEntryOpIndexKeyData_2 = LogEntry<
    OpIndex,
    wasm_load_elimination_reducer::KeyData,
    SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
>;

pub type LogEntryStoreObservability = LogEntry<
    StoreObservability,
    MaybeRedundantStoresKeyData,
    SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
>;

pub type LogEntryValueNode = LogEntry<Ptr<ValueNode>, ObjectField, SnapshotTableEntry<Ptr<ValueNode>, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableSnapshotData<Value, KeyData = NoKeyData> {
    pub parent: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
    pub _of: PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableSnapshotData<Value, KeyData> {
    #[inline]
    pub unsafe fn new(parent: Ptr<Self>, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: INVALID_OFFSET, _of: PhantomData };
        this.depth = if !this.parent.is_null() { this.parent.depth.wrapping_add(1) } else { 0 };
        this
    }

    #[inline]
    pub unsafe fn common_ancestor(&self, mut other: Ptr<Self>) -> Ptr<Self> {
        let mut self_ = self.p();
        while other.depth > self_.depth {
            other = other.parent;
        }
        while self_.depth > other.depth {
            self_ = self_.parent;
        }
        while other != self_ {
            self_ = self_.parent;
            other = other.parent;
        }
        self_
    }

    #[inline]
    pub unsafe fn seal(&self, end: usize) {
        // DCHECK_WITH_MSG(!is_sealed(), "A Snapshot can only be sealed once");
        self.m().log_end = end;
    }

    #[inline]
    pub unsafe fn is_sealed(&self) -> bool { self.log_end != INVALID_OFFSET }
}

impl<Value: Copy, KeyData: Copy> NewWithObject<Ptr<SnapshotTableSnapshotData<Value, KeyData>>, usize>
    for SnapshotTableSnapshotData<Value, KeyData>
{
    #[inline(always)]
    unsafe fn new(parent: Ptr<SnapshotTableSnapshotData<Value, KeyData>>, log_begin: usize) -> Self {
        SnapshotTableSnapshotData::<Value, KeyData>::new(parent, log_begin)
    }
}

pub trait RevertCurrentSnapshot<Value, KeyData, T>: Sized {
    unsafe fn revert_current_snapshot(
        &self,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    );
}

pub trait RevertCurrentSnapshotNoChangeCallback: Sized {
    unsafe fn revert_current_snapshot(&self, change_callback: Ptr<NoChangeCallback>);
}

pub trait ReplaySnapshot<Value, KeyData, T>: Sized {
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    );
}

pub trait ReplaySnapshotNoChangeCallback<Value, KeyData>: Sized {
    unsafe fn replay_snapshot(
        &self,
        snapshot: Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
        change_callback: Ptr<NoChangeCallback>,
    );
}

impl SnapshotTable<bool> {
    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<bool>>,
        merge_fun: impl Fn(SnapshotTableKey<bool, NoKeyData>, Vector<bool>) -> bool + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = <SnapshotTableKey<bool, NoKeyData>>::with_entry(entry);
            let value: bool = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

impl SnapshotTable<MapMaskAndOr> {
    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<MapMaskAndOr>>,
        merge_fun: impl Fn(SnapshotTableKey<MapMaskAndOr, NoKeyData>, Vector<MapMaskAndOr>) -> MapMaskAndOr + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = <SnapshotTableKey<MapMaskAndOr, NoKeyData>>::with_entry(entry);
            let value: MapMaskAndOr = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

impl SnapshotTable<Type> {
    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Type>>,
        merge_fun: impl Fn(SnapshotTableKey<Type, NoKeyData>, Vector<Type>) -> Type + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = <SnapshotTableKey<Type, NoKeyData>>::with_entry(entry);
            let value: Type = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

impl SnapshotTable<Ptr<ValueNode>> {
    pub unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Ptr<ValueNode>>>,
        merge_fun: impl Fn(SnapshotTableKey<Ptr<ValueNode>, NoKeyData>, Vector<Ptr<ValueNode>>) -> Ptr<ValueNode> + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        check_le_2!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
        let predecessor_count = predecessors.size() as u32;
        if predecessor_count < 1 {
            return;
        }
        // The merging works by reserving `predecessor_count` many slots in
        // `merge_values` for every key that we find while going through the
        // predecessor logs. There, we place the values of the corresponding
        // predecessors, so that we can finally call the `merge_fun` by creating a
        // `base::Vector` pointing to the collected values inside of `merge_values`.
        // DCHECK(merge_values.empty());
        // DCHECK(merging_entries.empty());
        let common_ancestor = self.current_snapshot.parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = predecessors.index(i as usize).data;
            while predecessor != common_ancestor {
                let log_entries = self.log_entries(predecessor);
                let range = reversed(log_entries);
                let begin = range.begin_2();
                let end = range.end_2();
                while ne(begin, end) {
                    let entry = begin.deref();
                    self.record_merge_value(entry.table_entry, entry.new_value.p(), i, predecessor_count);
                    begin.inc();
                }
                predecessor = predecessor.parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(self.merging_entries.begin_mut(), self.merging_entries.end_mut()) {
            let key = <SnapshotTableKey<Ptr<ValueNode>, NoKeyData>>::with_entry(entry);
            let value: Ptr<ValueNode> = merge_fun(
                key,
                vector_of_with_size(
                    self.merge_values.index_mut(entry.merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            self.set(key, value);
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SnapshotTableBool as MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, i32>: merge_predecessors(&self, predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>, merge_fun: impl Fn(SnapshotTableKeyBool, Vector<bool>) -> i32 + Copy, change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy) = Self::merge_predecessors);
#[cfg(feature = "unittests")]
rt::forward!(SnapshotTableBool as MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, bool>: merge_predecessors(&self, predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>, merge_fun: impl Fn(SnapshotTableKeyBool, Vector<bool>) -> bool + Copy, change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy) = Self::merge_predecessors_bool);

impl MergePredecessorsNoChangeCallback<bool, NoKeyData, SnapshotTableEntryNoKeyData<bool>> for SnapshotTable<bool> {
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<bool>>,
        merge_fun: impl Fn(SnapshotTableKey<bool, NoKeyData>, Vector<bool>) -> bool + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        <SnapshotTable<bool>>::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

#[cfg(feature = "unittests")]
impl MergePredecessorsNoChangeCallback<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
    for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, Vector<i32>) -> i32 + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::merge_predecessors(
            self,
            predecessors,
            merge_fun,
            change_callback,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> as MergePredecessors<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>, i32>: merge_predecessors(&self, predecessors: Vector<SnapshotTableSnapshot<i32>>, merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, Vector<i32>) -> i32 + Copy, change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy) = Self::merge_predecessors_i32);

impl MergePredecessorsNoChangeCallback<MapMaskAndOr, NoKeyData, SnapshotTableEntryNoKeyData<MapMaskAndOr>>
    for SnapshotTable<MapMaskAndOr>
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<MapMaskAndOr>>,
        merge_fun: impl Fn(SnapshotTableKey<MapMaskAndOr, NoKeyData>, Vector<MapMaskAndOr>) -> MapMaskAndOr + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        <SnapshotTable<MapMaskAndOr>>::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessors<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>, OpIndex>
    for SnapshotTableOpIndexKeyData
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex, Vector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessors<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>, OpIndex>
    for SnapshotTableOpIndexVariableData
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, VariableData>>,
        merge_fun: impl Fn(Variable, Vector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexVariableData::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

impl
    MergePredecessors<
        OpIndex,
        wasm_load_elimination_reducer::KeyData,
        SnapshotTableEntry<OpIndex, wasm_load_elimination_reducer::KeyData>,
        OpIndex,
    > for SnapshotTableOpIndexKeyData_2
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex_2, Vector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

impl
    MergePredecessors<
        StoreObservability,
        MaybeRedundantStoresKeyData,
        SnapshotTableEntry<StoreObservability, MaybeRedundantStoresKeyData>,
        StoreObservability,
    > for SnapshotTableStoreObservability
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyStoreObservability, Vector<StoreObservability>) -> StoreObservability + Copy,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        SnapshotTableStoreObservability::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessorsNoChangeCallback<Type, NoKeyData, SnapshotTableEntryNoKeyData<Type>> for SnapshotTable<Type> {
    #[inline(always)]
    unsafe fn merge_predecessors(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<Type>>,
        merge_fun: impl Fn(SnapshotTableKey<Type, NoKeyData>, Vector<Type>) -> Type + Copy,
        change_callback: Ptr<NoChangeCallback>,
    ) {
        <SnapshotTable<Type>>::merge_predecessors(self, predecessors, merge_fun, change_callback)
    }
}

rt::forward!(SnapshotTable<Ptr<ValueNode>> as MergePredecessorsNoChangeCallback<Ptr<ValueNode>, NoKeyData, SnapshotTableEntryNoKeyData<Ptr<ValueNode>>>: merge_predecessors(&self, predecessors: Vector<SnapshotTableSnapshot<Ptr<ValueNode>>>, merge_fun: impl Fn(SnapshotTableKey<Ptr<ValueNode>, NoKeyData>, Vector<Ptr<ValueNode>>) -> Ptr<ValueNode> + Copy, change_callback: Ptr<NoChangeCallback>) = Self::merge_predecessors);
rt::forward!(FieldValuesTable as MergePredecessorsNoChangeCallback<Ptr<ValueNode>, ObjectField, SnapshotTableEntry<Ptr<ValueNode>, ObjectField>>: merge_predecessors(&self, predecessors: Vector<SnapshotTableSnapshot<Ptr<ValueNode>, ObjectField>>, merge_fun: impl Fn(Key, Vector<Ptr<ValueNode>>) -> Ptr<ValueNode> + Copy, change_callback: Ptr<NoChangeCallback>) = Self::merge_predecessors);
rt::forward!(SnapshotTable<ValueType> as MergePredecessorsNoChangeCallback<ValueType, NoKeyData, SnapshotTableEntryNoKeyData<ValueType>>: merge_predecessors(&self, predecessors: Vector<SnapshotTableSnapshot<ValueType>>, merge_fun: impl Fn(SnapshotTableKey<ValueType, NoKeyData>, Vector<ValueType>) -> ValueType + Copy, change_callback: Ptr<NoChangeCallback>) = Self::merge_predecessors);

/// ChangeTrackingSnapshotTable extends SnapshotTable by automatically invoking
/// on_new_key and on_value_change on the subclass whenever the table state changes.
/// This makes it easy to maintain consistent additional tables for faster lookup
/// of the state of the snapshot table, similar to how secondary indices can
/// speed-up lookups in database tables.
/// For example usage, see TEST_F(SnapshotTableTest, ChangeTrackingSnapshotTable)
/// in test/unittests/compiler/turboshaft/snapshot-table-unittest.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChangeTrackingSnapshotTable<Derived, Value, KeyData = VariableData> {
    pub base: SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
    pub _of: PhantomData<Derived>,
}

rt::derives!([Derived: Copy, Value: Copy, KeyData: Copy] ChangeTrackingSnapshotTable<Derived, Value, KeyData>, base: SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>);

impl<Derived: Copy, Value: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, Value, KeyData> {
    #[inline]
    pub unsafe fn construct(&self, p1: Ptr<Zone>)
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableSnapshotData<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableSnapshotData<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::construct(self, p1);
    }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(&self) {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::destroy::<N, M>(self);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list(
        &self,
        predecessors: initializer_list<SnapshotTableSnapshot<Value, KeyData>>,
    ) where
        Self: StartNewSnapshot<Value, KeyData>,
    {
        <Self as StartNewSnapshot<Value, KeyData>>::start_new_snapshot(self, vector_of_initializer_list(predecessors));
    }

    #[inline]
    pub unsafe fn new_key<const N: usize>(
        &self,
        data: KeyData,
        initial_value: Value,
    ) -> SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
    where
        SplitBufferConstructTransaction<
            Ptr<SnapshotTableEntry<Value, KeyData>>,
            RecyclingZoneAllocator<Ptr<SnapshotTableEntry<Value, KeyData>>>,
            SplitBufferRecyclingZoneAllocator<Ptr<SnapshotTableEntry<Value, KeyData>>>,
        >: rt::Destroy,
        unique_ptr_2<
            Ptr<SnapshotTableEntry<Value, KeyData>>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntry<Value, KeyData>>>,
            SnapshotTableEntry<Value, KeyData>,
        >: rt::Destroy,
    {
        let key = SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::new_key_with_initial_value::<N>(
            self,
            data,
            initial_value,
        );
        key
    }
}

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable = ChangeTrackingSnapshotTable<
    VariableTable<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_2 = ChangeTrackingSnapshotTable<
    VariableTable<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_3 = ChangeTrackingSnapshotTable<
    VariableTable<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_4 = ChangeTrackingSnapshotTable<
    VariableTable<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_5 = ChangeTrackingSnapshotTable<
    VariableTable<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_6 = ChangeTrackingSnapshotTable<
    VariableTable<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_7 = ChangeTrackingSnapshotTable<
    VariableTable<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_8 = ChangeTrackingSnapshotTable<
    VariableTable<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_9 = ChangeTrackingSnapshotTable<
    VariableTable<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_10 = ChangeTrackingSnapshotTable<
    VariableTable<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_11 = ChangeTrackingSnapshotTable<
    VariableTable<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_12 = ChangeTrackingSnapshotTable<
    VariableTable<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_13 = ChangeTrackingSnapshotTable<
    VariableTable<MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_14 = ChangeTrackingSnapshotTable<
    VariableTable<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_15 = ChangeTrackingSnapshotTable<
    VariableTable<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_16 = ChangeTrackingSnapshotTable<
    VariableTable<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_17 = ChangeTrackingSnapshotTable<
    VariableTable<SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>>,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_18 = ChangeTrackingSnapshotTable<
    VariableTable<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >,
    OpIndex,
>;

#[cfg(feature = "unittests")]
pub type ChangeTrackingSnapshotTableVariableTable_19 = ChangeTrackingSnapshotTable<
    VariableTable<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >,
    OpIndex,
>;

pub type ChangeTrackingSnapshotTableVariableTable_20 = ChangeTrackingSnapshotTable<
    VariableTable<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >,
    OpIndex,
>;

impl ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<OpIndex, KeyData>>) {
        SnapshotTableOpIndexKeyData::start_new_snapshot(
            self,
            predecessors,
            move |key: SnapshotTableKeyOpIndex, old_value: OpIndex, new_value: OpIndex| {
                self.p().cast::<MemoryContentTable>().on_value_change(key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKeyOpIndex, new_value: OpIndex) {
        let old_value = *self.get(key);
        if SnapshotTableOpIndexKeyData::set(self, key, new_value) {
            self.p().cast::<MemoryContentTable>().on_value_change(key, old_value, *self.get(key));
        }
    }

    #[inline]
    pub unsafe fn new_key_memory_content_table(
        &self,
        data: KeyData,
        initial_value: OpIndex,
    ) -> SnapshotTableKeyOpIndex {
        let key = SnapshotTableOpIndexKeyData::new_key_with_initial_value::<8>(self, data, initial_value);
        self.p().cast::<MemoryContentTable>().on_new_key(key, *self.get(key));
        key
    }
}

impl ChangeTrackingSnapshotTable<VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>, OpIndex> {
    #[inline]
    pub unsafe fn start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<OpIndex, VariableData>>) {
        SnapshotTableOpIndexVariableData::start_new_snapshot(
            self,
            predecessors,
            move |key: Variable, old_value: OpIndex, new_value: OpIndex| {
                self.p()
                    .cast::<VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>>()
                    .on_value_change(key, old_value, new_value);
            },
        );
    }
}

impl ChangeTrackingSnapshotTable<WasmMemoryContentTable, OpIndex, wasm_load_elimination_reducer::KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>,
    ) {
        SnapshotTableOpIndexKeyData_2::start_new_snapshot(
            self,
            predecessors,
            move |key: SnapshotTableKeyOpIndex_2, old_value: OpIndex, new_value: OpIndex| {
                self.p().cast::<WasmMemoryContentTable>().on_value_change(key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKeyOpIndex_2, new_value: OpIndex) {
        let old_value = *self.get(key);
        if SnapshotTableOpIndexKeyData_2::set(self, key, new_value) {
            self.p().cast::<WasmMemoryContentTable>().on_value_change(key, old_value, *self.get(key));
        }
    }

    #[inline]
    pub unsafe fn new_key_wasm_memory_content_table(
        &self,
        data: wasm_load_elimination_reducer::KeyData,
        initial_value: OpIndex,
    ) -> SnapshotTableKeyOpIndex_2 {
        let key = SnapshotTableOpIndexKeyData_2::new_key_with_initial_value::<8>(self, data, initial_value);
        self.p().cast::<WasmMemoryContentTable>().on_new_key(key, *self.get(key));
        key
    }
}

impl<Derived: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, OpIndex, KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_snapshot_table_snapshot(&self, parent: SnapshotTableSnapshot<OpIndex, KeyData>)
    where
        Self: StartNewSnapshot<OpIndex, KeyData>,
    {
        self.start_new_snapshot_initializer_list(initializer_list::of(&[parent]));
    }

    #[inline]
    pub unsafe fn set_no_notify(
        &self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) {
        SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::set(self, key, new_value);
    }
}

#[cfg(feature = "unittests")]
impl ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun<T: Copy>(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, Vector<bool>) -> T + Copy,
    ) where
        SnapshotTableBool: MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, T>,
    {
        SnapshotTableBool::start_new_snapshot_closure::<T>(
            self,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKeyBool, old_value: bool, new_value: bool| {
                self.p().cast::<TestBodyTable>().on_value_change(key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_with_merge_fun<T: Copy>(
        &self,
        predecessors: initializer_list<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, Vector<bool>) -> T + Copy,
    ) where
        SnapshotTableBool: MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, T>,
    {
        self.start_new_snapshot_with_merge_fun(vector_of_initializer_list(predecessors), merge_fun);
    }
}

impl ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyStoreObservability, Vector<StoreObservability>) -> StoreObservability + Copy,
    ) {
        SnapshotTableStoreObservability::start_new_snapshot_closure::<StoreObservability>(
            self,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKeyStoreObservability,
                  old_value: StoreObservability,
                  new_value: StoreObservability| {
                self.p().cast::<MaybeRedundantStoresTable>().on_value_change(key, old_value, new_value);
            },
        );
    }
}

impl ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex, Vector<OpIndex>) -> OpIndex + Copy,
    ) {
        SnapshotTableOpIndexKeyData::start_new_snapshot_closure::<OpIndex>(
            self,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKeyOpIndex, old_value: OpIndex, new_value: OpIndex| {
                self.p().cast::<MemoryContentTable>().on_value_change(key, old_value, new_value);
            },
        );
    }
}

impl<T: Copy> ChangeTrackingSnapshotTable<VariableTable<T>, OpIndex> {
    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, VariableData>>,
        merge_fun: impl Fn(Variable, Vector<OpIndex>) -> OpIndex + Copy,
    ) {
        SnapshotTableOpIndexVariableData::start_new_snapshot_closure::<OpIndex>(
            self,
            predecessors,
            merge_fun,
            move |key: Variable, old_value: OpIndex, new_value: OpIndex| {
                self.p().cast::<VariableTable<T>>().on_value_change(key, old_value, new_value);
            },
        );
    }

    #[inline]
    pub unsafe fn set(&self, key: Variable, new_value: OpIndex) {
        let old_value = *self.get(key);
        if SnapshotTableOpIndexVariableData::set(self, key, new_value) {
            self.p().cast::<VariableTable<T>>().on_value_change(key, old_value, *self.get(key));
        }
    }
}

impl ChangeTrackingSnapshotTable<WasmMemoryContentTable, OpIndex, wasm_load_elimination_reducer::KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun(
        &self,
        predecessors: Vector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex_2, Vector<OpIndex>) -> OpIndex + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::start_new_snapshot_closure::<OpIndex>(
            self,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKeyOpIndex_2, old_value: OpIndex, new_value: OpIndex| {
                self.p().cast::<WasmMemoryContentTable>().on_value_change(key, old_value, new_value);
            },
        );
    }
}

impl ChangeTrackingSnapshotTable<MaybeRedundantStoresTable, StoreObservability, MaybeRedundantStoresKeyData> {
    #[inline]
    pub unsafe fn set(&self, key: SnapshotTableKeyStoreObservability, new_value: StoreObservability) {
        let old_value = *self.get(key);
        if SnapshotTableStoreObservability::set(self, key, new_value) {
            self.p().cast::<MaybeRedundantStoresTable>().on_value_change(key, old_value, *self.get(key));
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData> as StartNewSnapshot<bool, TestBodyKeyData>: start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<bool, TestBodyKeyData>>) = Self::start_new_snapshot);
rt::forward!(ChangeTrackingSnapshotTable<MemoryContentTable, OpIndex, KeyData> as StartNewSnapshot<OpIndex, KeyData>: start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<OpIndex, KeyData>>) = Self::start_new_snapshot);
rt::forward!(ChangeTrackingSnapshotTable<VariableTable<LoopStackCheckElisionReducer<LoopUnrollingReducer>>, OpIndex> as StartNewSnapshot<OpIndex, VariableData>: start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<OpIndex, VariableData>>) = Self::start_new_snapshot);
rt::forward!(ChangeTrackingSnapshotTable<WasmMemoryContentTable, OpIndex, wasm_load_elimination_reducer::KeyData> as StartNewSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>: start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>) = Self::start_new_snapshot);

pub trait StartNewSnapshot<Value, KeyData>: Sized {
    unsafe fn start_new_snapshot(&self, predecessors: Vector<SnapshotTableSnapshot<Value, KeyData>>);
}
