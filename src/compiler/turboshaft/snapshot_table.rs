// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/snapshot-table.h

use crate::include::v8_maybe;
use crate::lib::deque::DequeRecyclingZoneAllocator;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{ne_2, reverse_iterator};
use crate::lib::memory::{__allocator_destructor, unique_ptr_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, SplitBufferRecyclingZoneAllocator};
use crate::src::base::flags::Eq;
use crate::src::base::iterator::{reversed, reversed_ref};
use crate::src::base::logging::check_le_4;
use crate::src::base::vector::{ConstVector, Vector, vector_of_initializer_list, vector_of_with_size};
use crate::src::codegen::compiler;
use crate::src::compiler::turboshaft::{snapshot_table_opindex, wasm_load_elimination_reducer};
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
    KeyData, LateLoadEliminationReducerMachineOptimizationReducer, MapMaskAndOr,
};
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{MaybeRedundantStoresKeyData, StoreObservability};
use crate::src::compiler::turboshaft::types::{Type, eq};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::VariableTable;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::turbolev_escape_analysis::ObjectField;
use crate::src::wasm::value_type::ValueType;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_allocator::RecyclingZoneAllocator;
use crate::src::zone::zone_containers::{ZoneDeque, ZoneVector};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::iterator::ReverseIteratorLogEntry;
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
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::IntVector;
#[cfg(feature = "libv8.so")]
use crate::src::base::growing_circular_queue::Allocate;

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

pub type Key = SnapshotTableKey<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTableKey<Value, KeyData, T> {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.entry == other.entry }

    #[inline]
    pub unsafe fn new() -> Self { Self { entry: ptr::null_mut(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_entry(entry: *mut T) -> Self { Self { entry, _of: PhantomData } }
}

impl<Value: Copy, KeyData: Copy> SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>> {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut KeyData { (*this).entry as *mut KeyData }

    #[inline]
    pub unsafe fn valid(self) -> bool { !self.entry.is_null() }
}

impl<Value: Copy, KeyData: Copy, T: Copy> Eq<SnapshotTableKey<Value, KeyData, T>>
    for SnapshotTableKey<Value, KeyData, T>
{
    #[inline(always)]
    unsafe fn eq(this: Self, other: Self) -> bool { SnapshotTableKey::<Value, KeyData, T>::eq(this, other) }
}

impl<Value: Copy, KeyData: Copy, T: Copy> v8_maybe::New for SnapshotTableKey<Value, KeyData, T> {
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
    pub log: ZoneVector<LogEntry<Value, KeyData, T>>,
    pub root_snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub current_snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
    /// The following members are only used temporarily during a merge operation
    /// or when creating a new snapshot.
    /// They are declared here to recycle the memory, avoiding repeated
    /// Zone-allocation.
    pub merging_entries: ZoneVector<*mut T>,
    pub merge_values: ZoneVector<Value>,
    pub path: ZoneVector<*mut SnapshotTableSnapshotData<Value, KeyData>>,
    pub _of: PhantomData<KeyData>,
}

#[cfg(feature = "unittests")]
pub type SnapshotTableBool = SnapshotTable<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>>;

impl<Value: Copy, KeyData: Copy, T: Copy> SnapshotTable<Value, KeyData, T> {
    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        ZoneDeque::destroy::<16, 16>(&raw mut (*this).snapshots);
        ZoneDeque::destroy::<N, M>(&raw mut (*this).table);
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
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<Value, KeyData, T> + ReplaySnapshot<Value, KeyData, T>,
    {
        // DCHECK(current_snapshot->is_sealed());
        Self::move_to_new_snapshot(this, predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_no_change_callback(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: *const NoChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        // DCHECK(current_snapshot->is_sealed());
        Self::move_to_new_snapshot_no_change_callback(this, predecessors, change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: *const NoChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        Self::start_new_snapshot_no_change_callback(this, vector_of_initializer_list(predecessors), change_callback);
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
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        Self::start_new_snapshot_initializer_list(this, initializer_list::of(&[parent]), change_callback);
    }

    #[inline]
    pub unsafe fn start_new_snapshot_closure<U: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, ConstVector<Value>) -> U + Copy,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<Value, KeyData, T>
            + ReplaySnapshot<Value, KeyData, T>
            + MergePredecessors<Value, KeyData, T, U>,
    {
        Self::start_new_snapshot(this, predecessors, change_callback);
        <Self as MergePredecessors<Value, KeyData, T, U>>::merge_predecessors(
            this,
            predecessors,
            merge_fun,
            change_callback,
        );
    }

    #[inline]
    pub unsafe fn start_new_snapshot_closure_no_change_callback(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, ConstVector<Value>) -> Value + Copy,
        change_callback: *const NoChangeCallback,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback
            + ReplaySnapshotNoChangeCallback<Value, KeyData>
            + MergePredecessorsNoChangeCallback<Value, KeyData, T>,
    {
        Self::start_new_snapshot_no_change_callback(this, predecessors, change_callback);
        <Self as MergePredecessorsNoChangeCallback<Value, KeyData, T>>::merge_predecessors(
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
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        (*this).zone = zone;
        (*this).table = ZoneDeque::new((*this).zone);
        (*this).snapshots = ZoneDeque::new((*this).zone);
        (*this).log = ZoneVector::new((*this).zone);
        (*this).merging_entries = ZoneVector::new((*this).zone);
        (*this).merge_values = ZoneVector::new((*this).zone);
        (*this).path = ZoneVector::new((*this).zone);
        (*this).root_snapshot = Self::new_snapshot(this, ptr::null_mut());
        SnapshotTableSnapshotData::seal((*this).root_snapshot, 0);
        (*this).current_snapshot = (*this).root_snapshot;
    }

    #[cfg(not(feature = "libv8.so"))]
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
            SplitBufferRecyclingZoneAllocator<*mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut T, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::with_entry(DequeRecyclingZoneAllocator::emplace_back_snapshot_table_entry::<N>(
            &raw mut (*this).table.base,
            &mut <T as New<Value, KeyData>>::new(initial_value, data),
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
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
            SplitBufferRecyclingZoneAllocator<*mut T>,
        >: rt::Destroy,
        unique_ptr_2<*mut T, __allocator_destructor<RecyclingZoneAllocator<T>>, T>: rt::Destroy,
        T: New<Value, KeyData>,
    {
        SnapshotTableKey::with_entry(DequeRecyclingZoneAllocator::emplace_back_snapshot_table_entry_2::<N>(
            &raw mut (*this).table.base,
            &mut <T as New<Value, KeyData>>::new(initial_value, data),
        ))
    }

    /// Returns true if {current_snapshot} is sealed.
    #[inline]
    pub unsafe fn is_sealed(this: *mut Self) -> bool { SnapshotTableSnapshotData::is_sealed((*this).current_snapshot) }

    #[inline]
    pub unsafe fn new_snapshot(
        this: *mut Self,
        mut parent: *mut SnapshotTableSnapshotData<Value, KeyData>,
    ) -> *mut SnapshotTableSnapshotData<Value, KeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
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
            &mut ZoneVector::size(&raw const (*this).log),
        )
    }

    #[inline]
    pub unsafe fn log_entries(
        this: *mut Self,
        s: *mut SnapshotTableSnapshotData<Value, KeyData>,
    ) -> Vector<LogEntry<Value, KeyData, T>> {
        vector_of_with_size(
            ZoneVector::index_mut(&raw mut (*this).log, (*s).log_begin),
            (*s).log_end.wrapping_sub((*s).log_begin),
        )
    }

    pub unsafe fn move_to_new_snapshot(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    ) -> *mut SnapshotTableSnapshotData<Value, KeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshot<Value, KeyData, T> + ReplaySnapshot<Value, KeyData, T>,
    {
        // DCHECK_WITH_MSG(current_snapshot->is_sealed(), "A new Snapshot was opened before the previous Snapshot was
        //     sealed");
        let mut common_ancestor: *mut SnapshotTableSnapshotData<Value, KeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot;
        } else {
            common_ancestor = (*predecessors.front()).data;
            let range = predecessors.sub_vector_from(1);
            for s in rt::values(range.begin(), range.end()) {
                common_ancestor = SnapshotTableSnapshotData::common_ancestor(common_ancestor, s.data);
            }
        }
        let go_back_to = SnapshotTableSnapshotData::common_ancestor(common_ancestor, (*this).current_snapshot);
        while (*this).current_snapshot != go_back_to {
            <Self as RevertCurrentSnapshot<Value, KeyData, T>>::revert_current_snapshot(this, change_callback);
        }
        // Replay to common_ancestor.
        ZoneVector::clear(&raw mut (*this).path);
        let mut s = common_ancestor;
        while s != go_back_to {
            ZoneVector::push_back_copy(&raw mut (*this).path, &raw const s);
            s = (*s).parent;
        }
        let range = reversed::<_, *mut *mut SnapshotTableSnapshotData<Value, KeyData>, _>(&raw mut (*this).path);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let mut s = *begin.deref();
            <Self as ReplaySnapshot<Value, KeyData, T>>::replay_snapshot(this, s, change_callback);
            reverse_iterator::<*mut *mut SnapshotTableSnapshotData<Value, KeyData>>::inc_2(&raw mut begin);
        }
        // DCHECK_EQ(current_snapshot, common_ancestor);
        let new_snapshot = Self::new_snapshot(this, common_ancestor);
        (*this).current_snapshot = new_snapshot;
        new_snapshot
    }

    pub unsafe fn move_to_new_snapshot_no_change_callback(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        change_callback: *const NoChangeCallback,
    ) -> *mut SnapshotTableSnapshotData<Value, KeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        Self: RevertCurrentSnapshotNoChangeCallback + ReplaySnapshotNoChangeCallback<Value, KeyData>,
    {
        // DCHECK_WITH_MSG(current_snapshot->is_sealed(), "A new Snapshot was opened before the previous Snapshot was
        //     sealed");
        let mut common_ancestor: *mut SnapshotTableSnapshotData<Value, KeyData>;
        if predecessors.empty() {
            common_ancestor = (*this).root_snapshot;
        } else {
            common_ancestor = (*predecessors.front()).data;
            let range = predecessors.sub_vector_from(1);
            for s in rt::values(range.begin(), range.end()) {
                common_ancestor = SnapshotTableSnapshotData::common_ancestor(common_ancestor, s.data);
            }
        }
        let go_back_to = SnapshotTableSnapshotData::common_ancestor(common_ancestor, (*this).current_snapshot);
        while (*this).current_snapshot != go_back_to {
            <Self as RevertCurrentSnapshotNoChangeCallback>::revert_current_snapshot(this, change_callback);
        }
        // Replay to common_ancestor.
        ZoneVector::clear(&raw mut (*this).path);
        let mut s = common_ancestor;
        while s != go_back_to {
            ZoneVector::push_back_copy(&raw mut (*this).path, &raw const s);
            s = (*s).parent;
        }
        let range = reversed::<_, *mut *mut SnapshotTableSnapshotData<Value, KeyData>, _>(&raw mut (*this).path);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let mut s = *begin.deref();
            <Self as ReplaySnapshotNoChangeCallback<Value, KeyData>>::replay_snapshot(this, s, change_callback);
            reverse_iterator::<*mut *mut SnapshotTableSnapshotData<Value, KeyData>>::inc_2(&raw mut begin);
        }
        // DCHECK_EQ(current_snapshot, common_ancestor);
        let new_snapshot = Self::new_snapshot(this, common_ancestor);
        (*this).current_snapshot = new_snapshot;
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

pub type FieldValuesTable = SnapshotTable<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableSnapshot<Value, KeyData = NoKeyData> {
    pub data: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub _of: PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn new(data: *mut SnapshotTableSnapshotData<Value, KeyData>) -> Self { Self { data, _of: PhantomData } }

    #[inline]
    pub unsafe fn from_ptr(data: *mut SnapshotTableSnapshotData<Value, KeyData>) -> Self {
        Self { data, _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeSnapshot<Value, KeyData = NoKeyData> {
    pub data: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub _of: PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> MaybeSnapshot<Value, KeyData> {
    #[inline]
    pub unsafe fn has_value(self) -> bool { !self.data.is_null() }

    #[inline]
    // DCHECK(has_value());
    pub unsafe fn value(self) -> SnapshotTableSnapshot<Value, KeyData> { SnapshotTableSnapshot::from_ptr(self.data) }

    #[inline]
    pub unsafe fn new() -> Self { Self { data: ptr::null_mut(), _of: PhantomData } }

    #[inline]
    pub unsafe fn with_snapshot(snapshot: SnapshotTableSnapshot<Value, KeyData>) -> Self {
        Self { data: snapshot.data, _of: PhantomData }
    }
}

impl MaybeSnapshot<*const ValueNode> {
    #[inline]
    pub unsafe fn set(this: *mut Self, snapshot: SnapshotTableSnapshot<*const ValueNode>) {
        (*this).data = snapshot.data;
    }
}

pub const INVALID_OFFSET: usize = usize::MAX;

impl SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_closure(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        Self::start_new_snapshot_closure_no_change_callback(
            this,
            vector_of_initializer_list(predecessors),
            merge_fun,
            change_callback,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            change_callback(
                SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            ReverseIteratorLogEntry::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<i32>,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    #[cfg(feature = "unittests")]
    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    ReverseIteratorLogEntry::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKey::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::with_entry(entry);
            let value: i32 = merge_fun(
                key,
                vector_of_with_size::<*const i32, ConstVector<i32>>(
                    IntVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::set_i32(this, key, value);
        }
    }
}

impl<Value: Copy, KeyData: Copy> SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>> {
    #[inline]
    pub unsafe fn seal(this: *mut Self) -> SnapshotTableSnapshot<Value, KeyData> {
        SnapshotTableSnapshotData::seal((*this).current_snapshot, ZoneVector::size(&raw const (*this).log));
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            (*entry).last_merged_predecessor = SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR;
            (*entry).merge_offset = SNAPSHOT_TABLE_NO_MERGE_OFFSET;
        }
        ZoneVector::clear(&raw mut (*this).merge_values);
        ZoneVector::clear(&raw mut (*this).merging_entries);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot).log_begin == (*(*this).current_snapshot).log_end {
            let parent = (*(*this).current_snapshot).parent;
            // DCHECK_EQ(current_snapshot, &snapshots.back());
            DequeRecyclingZoneAllocator::pop_back::<16>(&raw mut (*this).snapshots.base);
            (*this).current_snapshot = parent;
            return SnapshotTableSnapshot::new(parent);
        }
        SnapshotTableSnapshot::new((*this).current_snapshot)
    }

    #[inline]
    pub unsafe fn get(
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
    pub unsafe fn get_predecessor_value(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        predecessor_index: i32,
    ) -> *const Value {
        // DCHECK(!current_snapshot->is_sealed());
        // DCHECK(snapshot_was_created_with_merge);
        if (*key.entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            return Self::get(this, key);
        }
        ZoneVector::index_mut(
            &raw mut (*this).merge_values,
            (*key.entry).merge_offset.wrapping_add(predecessor_index as u32) as usize,
        )
    }

    pub unsafe fn record_merge_value(
        this: *mut Self,
        entry: *mut SnapshotTableEntry<Value, KeyData>,
        value: *const Value,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // DCHECK_NE(entry.merge_offset, kNoMergeOffset);
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            // DCHECK_EQ(entry.last_merged_predecessor, kNoMergedPredecessor);
            check_le_4!(
                ZoneVector::size(&raw const (*this).merge_values).wrapping_add(predecessor_count as usize),
                u32::MAX,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector::size(&raw const (*this).merge_values) as u32;
            ZoneVector::push_back(&raw mut (*this).merging_entries, &mut { entry });
            ZoneVector::insert_ptr_ptr(
                &raw mut (*this).merge_values,
                ZoneVector::end_mut(&raw mut (*this).merge_values),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector::index_mut(
            &raw mut (*this).merge_values,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl<Value: Copy> SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>> {
    #[inline]
    pub unsafe fn seal(this: *mut Self) -> SnapshotTableSnapshot<Value> {
        SnapshotTableSnapshotData::seal((*this).current_snapshot, ZoneVector::size(&raw const (*this).log));
        // Reseting the entries' `merge_offset` and `last_merged_predecessor`
        // fields, so that they are cleared for the next Merge.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            (*entry).last_merged_predecessor = SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR;
            (*entry).merge_offset = SNAPSHOT_TABLE_NO_MERGE_OFFSET;
        }
        ZoneVector::clear(&raw mut (*this).merge_values);
        ZoneVector::clear(&raw mut (*this).merging_entries);
        // Optimization: If nothing changed in the new snapshot, we discard it and
        // use its parent instead.
        if (*(*this).current_snapshot).log_begin == (*(*this).current_snapshot).log_end {
            let parent = (*(*this).current_snapshot).parent;
            // DCHECK_EQ(current_snapshot, &snapshots.back());
            DequeRecyclingZoneAllocator::pop_back::<16>(&raw mut (*this).snapshots.base);
            (*this).current_snapshot = parent;
            return SnapshotTableSnapshot::new(parent);
        }
        SnapshotTableSnapshot::new((*this).current_snapshot)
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
        // DCHECK(!current_snapshot->is_sealed());
        // DCHECK(snapshot_was_created_with_merge);
        if (*key.entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            return Self::get(this, key);
        }
        ZoneVector::index_mut(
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
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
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
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntry<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>>::inc_2(
                &raw mut begin,
            );
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot_no_change_callback(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value>,
        change_callback: *const NoChangeCallback,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn record_merge_value(
        this: *mut Self,
        entry: *mut SnapshotTableEntryNoKeyData<Value>,
        value: *const Value,
        predecessor_index: u32,
        predecessor_count: u32,
    ) {
        if predecessor_index == (*entry).last_merged_predecessor {
            // DCHECK_NE(entry.merge_offset, kNoMergeOffset);
            // We already recorded a later value for this predecessor, so we should skip
            // earlier values.
            return;
        }
        if (*entry).merge_offset == SNAPSHOT_TABLE_NO_MERGE_OFFSET {
            // Allocate space for the merge values. All the merge values are initialized
            // to the value from the parent snapshot. This way, we get the right value
            // for predecessors that did not change the value.
            // DCHECK_EQ(entry.last_merged_predecessor, kNoMergedPredecessor);
            check_le_4!(
                ZoneVector::size(&raw const (*this).merge_values).wrapping_add(predecessor_count as usize),
                u32::MAX,
                c"merge_values_.size() + predecessor_count <= std::numeric_limits<uint32_t>::max()"
            );
            (*entry).merge_offset = ZoneVector::size(&raw const (*this).merge_values) as u32;
            ZoneVector::push_back(&raw mut (*this).merging_entries, &mut { entry });
            ZoneVector::insert_ptr_ptr(
                &raw mut (*this).merge_values,
                ZoneVector::end_mut(&raw mut (*this).merge_values),
                predecessor_count as usize,
                &raw const (*entry).value,
            );
        }
        *ZoneVector::index_mut(
            &raw mut (*this).merge_values,
            (*entry).merge_offset.wrapping_add(predecessor_index) as usize,
        ) = *value;
        (*entry).last_merged_predecessor = predecessor_index;
    }
}

impl SnapshotTable<bool> {
    /// {Set} returns whether the {new_value} is different from the previous value.
    #[inline]
    pub unsafe fn set_bool(this: *mut Self, key: SnapshotTableKey<bool, NoKeyData>, new_value: bool) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<bool, NoKeyData, SnapshotTableEntryNoKeyData<bool>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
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
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<*const ValueNode, NoKeyData, SnapshotTableEntryNoKeyData<*const ValueNode>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl<Value: Copy> SnapshotTable<Value> {
    #[inline]
    pub unsafe fn set(this: *mut Self, key: SnapshotTableKey<Value, NoKeyData>, new_value: Value) -> bool
    where
        Value: Eq<Value>,
    {
        // DCHECK(!current_snapshot->is_sealed());
        if <Value as Eq<Value>>::eq((*key.entry).value, new_value) {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }

    #[inline]
    pub unsafe fn new_key_2<const N: usize>(this: *mut Self, initial_value: Value) -> SnapshotTableKey<Value, NoKeyData>
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableEntryNoKeyData<Value>,
            RecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntryNoKeyData<Value>>,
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

impl<KeyData: Copy> SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value.eq(new_value) {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTableStoreObservability {
    #[inline]
    pub unsafe fn set(this: *mut Self, key: SnapshotTableKeyStoreObservability, new_value: StoreObservability) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntryStoreObservability {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }
}

impl SnapshotTable<Type> {
    #[inline]
    pub unsafe fn set_type(this: *mut Self, key: SnapshotTableKey<Type, NoKeyData>, new_value: Type) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if eq(&raw const (*key.entry).value, &raw const new_value) {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<Type, NoKeyData, SnapshotTableEntryNoKeyData<Type>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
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
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntry::<*mut ValueNode, NoKeyData, SnapshotTableEntryNoKeyData<*mut ValueNode>> {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<*mut ValueNode>>,
        merge_fun: impl Fn(SnapshotTableKey<*mut ValueNode, NoKeyData>, ConstVector<*mut ValueNode>) -> *mut ValueNode
        + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<*mut ValueNode>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntry<*mut ValueNode>>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = <SnapshotTableKey<*mut ValueNode, NoKeyData>>::with_entry(entry);
            let value: *mut ValueNode = merge_fun(
                key,
                vector_of_with_size::<*const *mut ValueNode, ConstVector<*mut ValueNode>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::set_value_node(this, key, value);
        }
    }
}

impl FieldValuesTable {
    #[inline]
    pub unsafe fn set(this: *mut Self, key: Key, new_value: *mut ValueNode) -> bool {
        // DCHECK(!current_snapshot->is_sealed());
        if (*key.entry).value == new_value {
            return false;
        }
        ZoneVector::push_back(
            &raw mut (*this).log,
            &mut LogEntryValueNode {
                table_entry: key.entry,
                old_value: (*key.entry).value,
                new_value,
                _of: PhantomData,
            },
        );
        (*key.entry).value = new_value;
        true
    }

    #[inline]
    pub unsafe fn revert_current_snapshot(this: *mut Self, change_callback: *const NoChangeCallback) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntryValueNode;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntryValueNode>::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>,
        change_callback: *const NoChangeCallback,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>,
        merge_fun: impl Fn(Key, ConstVector<*mut ValueNode>) -> *mut ValueNode + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryValueNode;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryValueNode>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = Key::with_entry(entry);
            let value: *mut ValueNode = merge_fun(
                key,
                vector_of_with_size::<*const *mut ValueNode, ConstVector<*mut ValueNode>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::set(this, key, value);
        }
    }
}

#[cfg(feature = "unittests")]
impl SnapshotTableBool {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntryBool;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyBool::with_entry((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntryBool>::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyBool::with_entry((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }
}

impl SnapshotTableOpIndexKeyData {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntryOpIndexKeyData;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyOpIndex::with_entry((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntryOpIndexKeyData>::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyOpIndex::with_entry((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<OpIndex, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex, ConstVector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryOpIndexKeyData;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryOpIndexKeyData>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyOpIndex::with_entry(entry);
            let value: OpIndex = merge_fun(
                key,
                vector_of_with_size::<*const OpIndex, ConstVector<OpIndex>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTableOpIndexVariableData {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntryOpIndexVariableData;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(Variable::with_entry((*entry).table_entry), (*entry).new_value, (*entry).old_value);
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntryOpIndexVariableData>::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(Variable::with_entry((*entry).table_entry), (*entry).old_value, (*entry).new_value);
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<OpIndex, VariableData>>,
        merge_fun: impl Fn(Variable, ConstVector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryOpIndexVariableData;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryOpIndexVariableData>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = Variable::with_entry(entry);
            let value: OpIndex = merge_fun(
                key,
                vector_of_with_size::<*const OpIndex, ConstVector<OpIndex>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTableOpIndexKeyData_2 {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntryOpIndexKeyData_2;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyOpIndex_2::with_entry((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntryOpIndexKeyData_2>::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyOpIndex_2::with_entry((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex_2, ConstVector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryOpIndexKeyData_2;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryOpIndexKeyData_2>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyOpIndex_2::with_entry(entry);
            let value: OpIndex = merge_fun(
                key,
                vector_of_with_size::<*const OpIndex, ConstVector<OpIndex>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if Self::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

impl SnapshotTableStoreObservability {
    #[inline]
    pub unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        // DCHECK(current_snapshot->is_sealed());
        let log_entries = Self::log_entries(this, (*this).current_snapshot);
        let range = reversed_ref(log_entries);
        let mut begin = range.begin();
        let end = range.end();
        while ne_2(begin, end) {
            let entry = begin.deref() as *const LogEntryStoreObservability;
            // DCHECK_EQ(entry.table_entry.value, entry.new_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyStoreObservability::with_entry((*entry).table_entry),
                (*entry).new_value,
                (*entry).old_value,
            );
            (*(*entry).table_entry).value = (*entry).old_value;
            reverse_iterator::<*mut LogEntryStoreObservability>::inc_2(&raw mut begin);
        }
        (*this).current_snapshot = (*(*this).current_snapshot).parent;
        // DCHECK_NOT_NULL(current_snapshot);
    }

    #[inline]
    pub unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        // DCHECK_EQ(snapshot->parent, current_snapshot);
        let range = Self::log_entries(this, snapshot);
        for entry in rt::each(range.begin(), range.end()) {
            // DCHECK_EQ(entry.table_entry.value, entry.old_value);
            // DCHECK_NE(entry.new_value, entry.old_value);
            change_callback(
                SnapshotTableKeyStoreObservability::with_entry((*entry).table_entry),
                (*entry).old_value,
                (*entry).new_value,
            );
            (*(*entry).table_entry).value = (*entry).new_value;
        }
        (*this).current_snapshot = snapshot;
    }

    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyStoreObservability, ConstVector<StoreObservability>) -> StoreObservability + Copy,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntryStoreObservability;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntryStoreObservability>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = SnapshotTableKeyStoreObservability::with_entry(entry);
            let value: StoreObservability = merge_fun(
                key,
                vector_of_with_size::<*const StoreObservability, ConstVector<StoreObservability>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            let old_value = (*entry).value;
            if SnapshotTableStoreObservability::set(this, key, value) {
                change_callback(key, old_value, (*entry).value);
            }
        }
    }
}

pub const SNAPSHOT_TABLE_NO_MERGE_OFFSET: u32 = u32::MAX;

pub const SNAPSHOT_TABLE_NO_MERGED_PREDECESSOR: u32 = u32::MAX;

#[cfg(feature = "unittests")]
rt::forward!(SnapshotTableSnapshot<i32> as Eq<SnapshotTableSnapshot<i32>>: eq(this: Self, other: Self) -> bool = Self::eq);

impl<Value: Copy, KeyData: Copy> v8_maybe::New for MaybeSnapshot<Value, KeyData> {
    #[inline(always)]
    unsafe fn new() -> Self { MaybeSnapshot::<Value, KeyData>::new() }
}

pub trait MergePredecessors<Value, KeyData, T, U>: Sized {
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, ConstVector<Value>) -> U + Copy,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    );
}

pub trait MergePredecessorsNoChangeCallback<Value, KeyData, T>: Sized {
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, T>, ConstVector<Value>) -> Value + Copy,
        change_callback: *const NoChangeCallback,
    );
}

#[cfg(feature = "unittests")]
rt::forward!(SnapshotTableBool as Set<bool, TestBodyKeyData>: set(this: *mut Self, key: SnapshotTableKeyBool, new_value: bool) -> bool = Self::set);
rt::forward!(SnapshotTable<bool> as snapshot_table_opindex::Set<bool>: set(this: *mut Self, key: SnapshotTableKey<bool, NoKeyData>, new_value: bool) -> bool = Self::set_bool);
rt::forward!(SnapshotTable<MapMaskAndOr> as snapshot_table_opindex::Set<MapMaskAndOr>: set(this: *mut Self, key: SnapshotTableKey<MapMaskAndOr, NoKeyData>, new_value: MapMaskAndOr) -> bool = <SnapshotTable<MapMaskAndOr>>::set);
rt::forward!(SnapshotTable<ValueType> as snapshot_table_opindex::Set<ValueType>: set(this: *mut Self, key: SnapshotTableKey<ValueType, NoKeyData>, new_value: ValueType) -> bool = <SnapshotTable<ValueType>>::set);

impl<KeyData: Copy> Set<OpIndex, KeyData> for SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> {
    #[inline(always)]
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        new_value: OpIndex,
    ) -> bool {
        SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::set(this, key, new_value)
    }
}

rt::forward!(SnapshotTableStoreObservability as Set<StoreObservability, MaybeRedundantStoresKeyData>: set(this: *mut Self, key: SnapshotTableKeyStoreObservability, new_value: StoreObservability) -> bool = Self::set);

pub trait New<Value, KeyData>: Sized {
    unsafe fn new(value: Value, data: KeyData) -> Self;
}

#[cfg(feature = "unittests")]
impl RevertCurrentSnapshot<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>> for SnapshotTableBool {
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        SnapshotTableBool::revert_current_snapshot(this, change_callback)
    }
}

impl<Value: Copy> RevertCurrentSnapshotNoChangeCallback
    for SnapshotTable<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(this: *mut Self, change_callback: *const NoChangeCallback) {
        SnapshotTable::<Value, NoKeyData, SnapshotTableEntryNoKeyData<Value>>::revert_current_snapshot_no_change_callback(this, change_callback)
    }
}

#[cfg(feature = "unittests")]
impl RevertCurrentSnapshot<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
    for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::revert_current_snapshot(
            this,
            change_callback,
        )
    }
}

impl RevertCurrentSnapshot<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> for SnapshotTableOpIndexKeyData {
    #[inline(always)]
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData::revert_current_snapshot(this, change_callback)
    }
}

impl RevertCurrentSnapshot<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>
    for SnapshotTableOpIndexVariableData
{
    #[inline(always)]
    unsafe fn revert_current_snapshot(this: *mut Self, change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy) {
        SnapshotTableOpIndexVariableData::revert_current_snapshot(this, change_callback)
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
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::revert_current_snapshot(this, change_callback)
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
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        SnapshotTableStoreObservability::revert_current_snapshot(this, change_callback)
    }
}

rt::forward!(FieldValuesTable as RevertCurrentSnapshotNoChangeCallback: revert_current_snapshot(this: *mut Self, change_callback: *const NoChangeCallback) = Self::revert_current_snapshot);

#[cfg(feature = "unittests")]
impl ReplaySnapshot<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>> for SnapshotTableBool {
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<bool, TestBodyKeyData>,
        change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy,
    ) {
        SnapshotTableBool::replay_snapshot(this, snapshot, change_callback)
    }
}

impl<Value: Copy> ReplaySnapshotNoChangeCallback<Value, NoKeyData>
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

impl ReplaySnapshot<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
    for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<i32>,
        change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy,
    ) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::replay_snapshot(
            this,
            snapshot,
            change_callback,
        )
    }
}

impl ReplaySnapshot<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>> for SnapshotTableOpIndexKeyData {
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData::replay_snapshot(this, snapshot, change_callback)
    }
}

impl ReplaySnapshot<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>>
    for SnapshotTableOpIndexVariableData
{
    #[inline(always)]
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<OpIndex, VariableData>,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexVariableData::replay_snapshot(this, snapshot, change_callback)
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
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<OpIndex, wasm_load_elimination_reducer::KeyData>,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::replay_snapshot(this, snapshot, change_callback)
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
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<StoreObservability, MaybeRedundantStoresKeyData>,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        SnapshotTableStoreObservability::replay_snapshot(this, snapshot, change_callback)
    }
}

rt::forward!(FieldValuesTable as ReplaySnapshotNoChangeCallback<*mut ValueNode, ObjectField>: replay_snapshot(this: *mut Self, snapshot: *mut SnapshotTableSnapshotData<*mut ValueNode, ObjectField>, change_callback: *const NoChangeCallback) = Self::replay_snapshot);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogEntry<Value, KeyData = NoKeyData, T = SnapshotTableEntryNoKeyData<Value>> {
    pub table_entry: *mut T,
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

pub type LogEntryValueNode = LogEntry<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotTableSnapshotData<Value, KeyData = NoKeyData> {
    pub parent: *mut SnapshotTableSnapshotData<Value, KeyData>,
    pub depth: u32,
    pub log_begin: usize,
    pub log_end: usize,
    pub _of: PhantomData<(Value, KeyData)>,
}

impl<Value: Copy, KeyData: Copy> SnapshotTableSnapshotData<Value, KeyData> {
    #[inline]
    pub unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        let mut this = Self { parent, depth: 0, log_begin, log_end: INVALID_OFFSET, _of: PhantomData };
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
    pub unsafe fn seal(this: *mut Self, end: usize) {
        // DCHECK_WITH_MSG(!is_sealed(), "A Snapshot can only be sealed once");
        (*this).log_end = end;
    }

    #[inline]
    pub unsafe fn is_sealed(this: *const Self) -> bool { (*this).log_end != INVALID_OFFSET }
}

impl<Value: Copy, KeyData: Copy> compiler::New<*mut SnapshotTableSnapshotData<Value, KeyData>, usize>
    for SnapshotTableSnapshotData<Value, KeyData>
{
    #[inline(always)]
    unsafe fn new(parent: *mut Self, log_begin: usize) -> Self {
        SnapshotTableSnapshotData::<Value, KeyData>::new(parent, log_begin)
    }
}

pub trait RevertCurrentSnapshot<Value, KeyData, T>: Sized {
    unsafe fn revert_current_snapshot(
        this: *mut Self,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    );
}

pub trait RevertCurrentSnapshotNoChangeCallback: Sized {
    unsafe fn revert_current_snapshot(this: *mut Self, change_callback: *const NoChangeCallback);
}

pub trait ReplaySnapshot<Value, KeyData, T>: Sized {
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
        change_callback: impl Fn(SnapshotTableKey<Value, KeyData, T>, Value, Value) + Copy,
    );
}

pub trait ReplaySnapshotNoChangeCallback<Value, KeyData>: Sized {
    unsafe fn replay_snapshot(
        this: *mut Self,
        snapshot: *mut SnapshotTableSnapshotData<Value, KeyData>,
        change_callback: *const NoChangeCallback,
    );
}

impl SnapshotTable<bool> {
    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool>>,
        merge_fun: impl Fn(SnapshotTableKey<bool, NoKeyData>, ConstVector<bool>) -> bool + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<bool>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntry<bool>>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = <SnapshotTableKey<bool, NoKeyData>>::with_entry(entry);
            let value: bool = merge_fun(
                key,
                vector_of_with_size::<*const bool, ConstVector<bool>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            <SnapshotTable<bool>>::set_bool(this, key, value);
        }
    }
}

impl SnapshotTable<MapMaskAndOr> {
    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<MapMaskAndOr>>,
        merge_fun: impl Fn(SnapshotTableKey<MapMaskAndOr, NoKeyData>, ConstVector<MapMaskAndOr>) -> MapMaskAndOr + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<MapMaskAndOr>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntry<MapMaskAndOr>>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = <SnapshotTableKey<MapMaskAndOr, NoKeyData>>::with_entry(entry);
            let value: MapMaskAndOr = merge_fun(
                key,
                vector_of_with_size::<*const MapMaskAndOr, ConstVector<MapMaskAndOr>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::set(this, key, value);
        }
    }
}

impl SnapshotTable<Type> {
    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Type>>,
        merge_fun: impl Fn(SnapshotTableKey<Type, NoKeyData>, ConstVector<Type>) -> Type + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<Type>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntry<Type>>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = <SnapshotTableKey<Type, NoKeyData>>::with_entry(entry);
            let value: Type = merge_fun(
                key,
                vector_of_with_size::<*const Type, ConstVector<Type>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            <SnapshotTable<Type>>::set_type(this, key, value);
        }
    }
}

impl SnapshotTable<ValueType> {
    pub unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<ValueType>>,
        merge_fun: impl Fn(SnapshotTableKey<ValueType, NoKeyData>, ConstVector<ValueType>) -> ValueType + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        check_le_4!(predecessors.size(), u32::MAX, c"predecessors.size() <= std::numeric_limits<uint32_t>::max()");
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
        let common_ancestor = (*(*this).current_snapshot).parent;
        // Collect all the entries that require merging. For this, we walk the logs of
        // the predecessors backwards until reaching the common ancestor.
        for i in 0..predecessor_count {
            let mut predecessor = (*predecessors.index(i as usize)).data;
            while predecessor != common_ancestor {
                let log_entries = Self::log_entries(this, predecessor);
                let range = reversed_ref(log_entries);
                let mut begin = range.begin();
                let end = range.end();
                while ne_2(begin, end) {
                    let entry = begin.deref() as *const LogEntry<ValueType>;
                    Self::record_merge_value(
                        this,
                        (*entry).table_entry,
                        &raw const (*entry).new_value,
                        i,
                        predecessor_count,
                    );
                    reverse_iterator::<*mut LogEntry<ValueType>>::inc_2(&raw mut begin);
                }
                predecessor = (*predecessor).parent;
            }
        }
        // Actually perform the merging by calling the merge function and modifying
        // the table.
        for entry in rt::values(
            ZoneVector::begin_mut(&raw mut (*this).merging_entries),
            ZoneVector::end_mut(&raw mut (*this).merging_entries),
        ) {
            let key = <SnapshotTableKey<ValueType, NoKeyData>>::with_entry(entry);
            let value: ValueType = merge_fun(
                key,
                vector_of_with_size::<*const ValueType, ConstVector<ValueType>>(
                    ZoneVector::index_mut(&raw mut (*this).merge_values, (*entry).merge_offset as usize),
                    predecessor_count as usize,
                ),
            );
            Self::set(this, key, value);
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SnapshotTableBool as MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, i32>: merge_predecessors(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>, merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> i32 + Copy, change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy) = Self::merge_predecessors);
#[cfg(feature = "unittests")]
rt::forward!(SnapshotTableBool as MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, bool>: merge_predecessors(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<bool, TestBodyKeyData>>, merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> bool + Copy, change_callback: impl Fn(SnapshotTableKeyBool, bool, bool) + Copy) = Self::merge_predecessors_bool);

impl MergePredecessorsNoChangeCallback<bool, NoKeyData, SnapshotTableEntryNoKeyData<bool>> for SnapshotTable<bool> {
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<bool>>,
        merge_fun: impl Fn(SnapshotTableKey<bool, NoKeyData>, ConstVector<bool>) -> bool + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        <SnapshotTable<bool>>::merge_predecessors(this, predecessors, merge_fun, change_callback)
    }
}

#[cfg(feature = "unittests")]
impl MergePredecessorsNoChangeCallback<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
    for SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<i32>>,
        merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32
        + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        SnapshotTable::<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>::merge_predecessors(
            this,
            predecessors,
            merge_fun,
            change_callback,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SnapshotTable<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>> as MergePredecessors<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>, i32>: merge_predecessors(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<i32>>, merge_fun: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, ConstVector<i32>) -> i32 + Copy, change_callback: impl Fn(SnapshotTableKey<i32, NoKeyData, SnapshotTableEntryNoKeyData<i32>>, i32, i32) + Copy) = Self::merge_predecessors_i32);

impl MergePredecessorsNoChangeCallback<MapMaskAndOr, NoKeyData, SnapshotTableEntryNoKeyData<MapMaskAndOr>>
    for SnapshotTable<MapMaskAndOr>
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<MapMaskAndOr>>,
        merge_fun: impl Fn(SnapshotTableKey<MapMaskAndOr, NoKeyData>, ConstVector<MapMaskAndOr>) -> MapMaskAndOr + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        <SnapshotTable<MapMaskAndOr>>::merge_predecessors(this, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessors<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>, OpIndex>
    for SnapshotTableOpIndexKeyData
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<OpIndex, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex, ConstVector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData::merge_predecessors(this, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessors<OpIndex, VariableData, SnapshotTableEntry<OpIndex, VariableData>, OpIndex>
    for SnapshotTableOpIndexVariableData
{
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<OpIndex, VariableData>>,
        merge_fun: impl Fn(Variable, ConstVector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(Variable, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexVariableData::merge_predecessors(this, predecessors, merge_fun, change_callback)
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
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<OpIndex, wasm_load_elimination_reducer::KeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyOpIndex_2, ConstVector<OpIndex>) -> OpIndex + Copy,
        change_callback: impl Fn(SnapshotTableKeyOpIndex_2, OpIndex, OpIndex) + Copy,
    ) {
        SnapshotTableOpIndexKeyData_2::merge_predecessors(this, predecessors, merge_fun, change_callback)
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
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<StoreObservability, MaybeRedundantStoresKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyStoreObservability, ConstVector<StoreObservability>) -> StoreObservability + Copy,
        change_callback: impl Fn(SnapshotTableKeyStoreObservability, StoreObservability, StoreObservability) + Copy,
    ) {
        SnapshotTableStoreObservability::merge_predecessors(this, predecessors, merge_fun, change_callback)
    }
}

impl MergePredecessorsNoChangeCallback<Type, NoKeyData, SnapshotTableEntryNoKeyData<Type>> for SnapshotTable<Type> {
    #[inline(always)]
    unsafe fn merge_predecessors(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Type>>,
        merge_fun: impl Fn(SnapshotTableKey<Type, NoKeyData>, ConstVector<Type>) -> Type + Copy,
        change_callback: *const NoChangeCallback,
    ) {
        <SnapshotTable<Type>>::merge_predecessors(this, predecessors, merge_fun, change_callback)
    }
}

rt::forward!(SnapshotTable<*mut ValueNode> as MergePredecessorsNoChangeCallback<*mut ValueNode, NoKeyData, SnapshotTableEntryNoKeyData<*mut ValueNode>>: merge_predecessors(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<*mut ValueNode>>, merge_fun: impl Fn(SnapshotTableKey<*mut ValueNode, NoKeyData>, ConstVector<*mut ValueNode>) -> *mut ValueNode + Copy, change_callback: *const NoChangeCallback) = Self::merge_predecessors);
rt::forward!(FieldValuesTable as MergePredecessorsNoChangeCallback<*mut ValueNode, ObjectField, SnapshotTableEntry<*mut ValueNode, ObjectField>>: merge_predecessors(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<*mut ValueNode, ObjectField>>, merge_fun: impl Fn(Key, ConstVector<*mut ValueNode>) -> *mut ValueNode + Copy, change_callback: *const NoChangeCallback) = Self::merge_predecessors);
rt::forward!(SnapshotTable<ValueType> as MergePredecessorsNoChangeCallback<ValueType, NoKeyData, SnapshotTableEntryNoKeyData<ValueType>>: merge_predecessors(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<ValueType>>, merge_fun: impl Fn(SnapshotTableKey<ValueType, NoKeyData>, ConstVector<ValueType>) -> ValueType + Copy, change_callback: *const NoChangeCallback) = Self::merge_predecessors);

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
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy, Value: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, Value, KeyData> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, p1: *mut Zone)
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
    {
        SnapshotTable::construct(this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>, p1);
    }

    #[inline]
    pub unsafe fn destroy<const N: usize, const M: isize>(this: *mut Self) {
        SnapshotTable::destroy::<N, M>(this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>);
    }

    #[inline]
    pub unsafe fn start_new_snapshot(this: *mut Self, predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>)
    where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>: RevertCurrentSnapshot<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
            + ReplaySnapshot<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        Derived: OnValueChange<Value, KeyData>,
    {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::start_new_snapshot(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            predecessors,
            move |key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
                  old_value: Value,
                  new_value: Value| {
                <Derived as OnValueChange<Value, KeyData>>::on_value_change(
                    this as *mut Derived,
                    key,
                    old_value,
                    new_value,
                );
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
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>: RevertCurrentSnapshot<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
            + ReplaySnapshot<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        Derived: OnValueChange<Value, KeyData>,
    {
        Self::start_new_snapshot(this, vector_of_initializer_list(predecessors));
    }

    #[inline]
    pub unsafe fn start_new_snapshot_with_merge_fun<T: Copy>(
        this: *mut Self,
        predecessors: ConstVector<SnapshotTableSnapshot<Value, KeyData>>,
        merge_fun: impl Fn(SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>, ConstVector<Value>) -> T
        + Copy,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<Value, KeyData>>>,
            SnapshotTableSnapshotData<Value, KeyData>,
        >: rt::Destroy,
        SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>: RevertCurrentSnapshot<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
            + ReplaySnapshot<Value, KeyData, SnapshotTableEntry<Value, KeyData>>
            + MergePredecessors<Value, KeyData, SnapshotTableEntry<Value, KeyData>, T>,
        Derived: OnValueChange<Value, KeyData>,
    {
        SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::start_new_snapshot_closure::<T>(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            predecessors,
            merge_fun,
            move |key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
                  old_value: Value,
                  new_value: Value| {
                <Derived as OnValueChange<Value, KeyData>>::on_value_change(
                    this as *mut Derived,
                    key,
                    old_value,
                    new_value,
                );
            },
        );
    }

    #[inline]
    pub unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        new_value: Value,
    ) where
        SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>: Set<Value, KeyData>,
        Derived: OnValueChange<Value, KeyData>,
    {
        let old_value = *SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::get(
            this as *const SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            key,
        );
        if <SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>> as Set<Value, KeyData>>::set(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
            key,
            new_value,
        ) {
            <Derived as OnValueChange<Value, KeyData>>::on_value_change(
                this as *mut Derived,
                key,
                old_value,
                *SnapshotTable::<Value, KeyData, SnapshotTableEntry<Value, KeyData>>::get(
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
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<Value, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableEntry<Value, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntry<Value, KeyData>>>,
            SnapshotTableEntry<Value, KeyData>,
        >: rt::Destroy,
    {
        let key = SnapshotTable::new_key_with_initial_value::<N>(
            this as *mut SnapshotTable<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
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

impl<Derived: Copy, KeyData: Copy> ChangeTrackingSnapshotTable<Derived, OpIndex, KeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_snapshot_table_snapshot(
        this: *mut Self,
        parent: SnapshotTableSnapshot<OpIndex, KeyData>,
    ) where
        SplitBufferConstructTransaction<
            *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
            RecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableSnapshotData<OpIndex, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableSnapshotData<OpIndex, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableSnapshotData<OpIndex, KeyData>>>,
            SnapshotTableSnapshotData<OpIndex, KeyData>,
        >: rt::Destroy,
        SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>: RevertCurrentSnapshot<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>
            + ReplaySnapshot<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
        Derived: OnValueChange<OpIndex, KeyData>,
    {
        Self::start_new_snapshot_initializer_list(this, initializer_list::of(&[parent]));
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
            SplitBufferRecyclingZoneAllocator<*mut SnapshotTableEntry<OpIndex, KeyData>>,
        >: rt::Destroy,
        unique_ptr_2<
            *mut SnapshotTableEntry<OpIndex, KeyData>,
            __allocator_destructor<RecyclingZoneAllocator<SnapshotTableEntry<OpIndex, KeyData>>>,
            SnapshotTableEntry<OpIndex, KeyData>,
        >: rt::Destroy,
        Derived: OnNewKey<KeyData>,
    {
        let key = SnapshotTable::new_key_with_initial_value::<8>(
            this as *mut SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
            data,
            initial_value,
        );
        <Derived as OnNewKey<KeyData>>::on_new_key(
            this as *mut Derived,
            key,
            *SnapshotTable::<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>::get(
                this as *const SnapshotTable<OpIndex, KeyData, SnapshotTableEntry<OpIndex, KeyData>>,
                key,
            ),
        );
        key
    }
}

#[cfg(feature = "unittests")]
impl ChangeTrackingSnapshotTable<TestBodyTable, bool, TestBodyKeyData> {
    #[inline]
    pub unsafe fn start_new_snapshot_initializer_list_with_merge_fun<T: Copy>(
        this: *mut Self,
        predecessors: initializer_list<SnapshotTableSnapshot<bool, TestBodyKeyData>>,
        merge_fun: impl Fn(SnapshotTableKeyBool, ConstVector<bool>) -> T + Copy,
    ) where
        SnapshotTableBool: MergePredecessors<bool, TestBodyKeyData, SnapshotTableEntry<bool, TestBodyKeyData>, T>,
    {
        Self::start_new_snapshot_with_merge_fun::<T>(this, vector_of_initializer_list(predecessors), merge_fun);
    }
}

pub trait OnValueChange<T, U>: Sized {
    unsafe fn on_value_change(
        this: *mut Self,
        var: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>,
        old_value: T,
        new_value: T,
    );
}

pub trait Set<Value, KeyData>: Sized {
    unsafe fn set(
        this: *mut Self,
        key: SnapshotTableKey<Value, KeyData, SnapshotTableEntry<Value, KeyData>>,
        new_value: Value,
    ) -> bool;
}

pub trait OnNewKey<T>: Sized {
    unsafe fn on_new_key(
        this: *mut Self,
        key: SnapshotTableKey<OpIndex, T, SnapshotTableEntry<OpIndex, T>>,
        value: OpIndex,
    );
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/snapshot_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
