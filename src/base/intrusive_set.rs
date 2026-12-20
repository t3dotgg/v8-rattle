// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/intrusive-set.h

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
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducerMachineOptimizationReducer;
use crate::src::compiler::turboshaft::load_store_simplification_reducer::LoadStoreSimplificationReducer;
use crate::src::compiler::turboshaft::machine_optimization_reducer::MachineOptimizationReducer;
use crate::src::compiler::turboshaft::operations::VariableData;
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::snapshot_table::{
    SnapshotTableEntry, SnapshotTableKey, SnapshotTableKeyStoreObservability, Variable,
};
use crate::src::compiler::turboshaft::stack_check_lowering_reducer::StackCheckLoweringReducer;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::{
    GetActiveKeysIndex, MaybeRedundantStoresKeyData, StoreObservability,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::ValueNumberingReducer;
use crate::src::compiler::turboshaft::variable_reducer::GetActiveLoopVariablesIndex;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::zone::zone_containers::ZoneVector;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetIndex {
    pub value: usize,
}

impl IntrusiveSetIndex {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: Self::NOT_IN_SET } }

    pub const NOT_IN_SET: usize = usize::MAX;
}

/// A set of pointer-like values (`T`) that point to memory containing the
/// position inside of the set (`IntrusiveSetIndex`), to allow for O(1) insertion
/// and removal without using a hash table. This set is intrusive in the sense
/// that elements need to know their position inside of the set by storing an
/// `IntrusiveSetIndex` somewhere. In particular, all copies of a `T` value
/// should point to the same `IntrusiveSetIndex` instance. `GetIntrusiveSetIndex`
/// has to be a functor that produces `IntrusiveSetIndex&` given a `T`. The
/// reference has to remain valid and refer to the same memory location while the
/// element is in the set and until we finish iterating over the data structure
/// if the element is removed during iteration.
///
/// Add(T):     amortized O(1)
/// Contain(T): O(1)
/// Remove(T):  O(1)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSet<T, GetIntrusiveSetIndex> {
    pub elements: ZoneVector<T>,
    pub index_functor: GetIntrusiveSetIndex,
}

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_2 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_3 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetVariable_4 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_5 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >,
>;

pub type IntrusiveSetVariable_6 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_7 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_8 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_9 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetVariable_10 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_11 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >,
>;

pub type IntrusiveSetVariable_12 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_13 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_14 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetVariable_15 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type IntrusiveSetVariable_16 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_17 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_18 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetVariable_19 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetVariable_20 = IntrusiveSet<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

/// Since C++17, it is possible to have a sentinel end-iterator that is not an
/// iterator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetEndIterator<T, GetIntrusiveSetIndex> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, GetIntrusiveSetIndex)>,
}

/// This iterator supports insertion (newly inserted elements will be visited
/// as part of the iteration) and removal of the current element while
/// iterating. Removing previously visited elements is undefined behavior.
/// ATTENTION! The memory the removed element points to needs to remain alive
/// until the end of the iteration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrusiveSetIterator<T, GetIntrusiveSetIndex> {
    pub set: *const IntrusiveSet<T, GetIntrusiveSetIndex>,
    pub index: usize,
    /// If the current element is removed, another element is swapped in to the
    /// same position. We notice this by remembering the index memory location of
    /// the last retrieved element.
    pub last_index_location: *const usize,
}

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    IntrusiveSetIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn new(
        set: *const IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>,
    ) -> Self {
        Self { set, index: 0, last_index_location: std::ptr::null::<usize>() }
    }

    #[inline]
    pub unsafe fn deref(this: *mut Self) -> SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>
    where
        IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>: Index<T, U>,
    {
        let result = *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::index(
            &raw const (*(*this).set).elements,
            (*this).index,
        );
        (*this).last_index_location = <IntrusiveSet<
            SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>,
            GetIntrusiveSetIndex,
        > as Index<T, U>>::index((*this).set, result);
        result
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self
    where
        IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>: Index<T, U>,
    {
        // This iterator requires `operator*` being used before `operator++`.
        if (*this).index
            < ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::size(&raw const (*(*this).set).elements)
            && (*this).last_index_location
                == <IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> as Index<
                    T,
                    U,
                >>::index(
                    (*this).set,
                    *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::index(
                        &raw const (*(*this).set).elements,
                        (*this).index,
                    ),
                ) as *const usize
        {
            (*this).index = (*this).index.wrapping_add(1);
        }
        this
    }

    #[inline]
    pub unsafe fn ne(
        this: *const Self,
        p1: IntrusiveSetEndIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>,
    ) -> bool {
        (*this).index
            < ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::size(&raw const (*(*this).set).elements)
    }
}

impl<T: Copy, U: Copy, GetIntrusiveSetIndex: Copy>
    IntrusiveSet<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>
{
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        container: *mut ZoneVector<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>,
        index_functor: GetIntrusiveSetIndex,
    ) {
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::construct_move(
            &raw mut (*this).elements,
            container,
        );
    }

    /// Adding elements while iterating is allowed.
    #[inline]
    pub unsafe fn add(this: *mut Self, x: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>)
    where
        Self: Index<T, U>,
    {
        *<Self as Index<T, U>>::index(this, x) =
            ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::size(&raw const (*this).elements);
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::push_back_copy(
            &raw mut (*this).elements,
            &raw const x,
        );
    }

    /// Removing while iterating is allowed under very specific circumstances. See
    /// comment on `IntrusiveSet::iterator`.
    #[inline]
    pub unsafe fn remove(this: *mut Self, x: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>)
    where
        Self: Index<T, U>,
    {
        let index = <Self as Index<T, U>>::index(this, x);
        *<Self as Index<T, U>>::index(
            this,
            *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::back_mut(&raw mut (*this).elements),
        ) = *index;
        *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::index_mut(&raw mut (*this).elements, *index) =
            *ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::back_mut(&raw mut (*this).elements);
        *index = IntrusiveSetIndex::NOT_IN_SET;
        ZoneVector::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>>::pop_back(&raw mut (*this).elements);
    }

    /// These iterators are only intended for range-based for loops.
    #[inline]
    pub unsafe fn begin(
        this: *const Self,
    ) -> IntrusiveSetIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> {
        IntrusiveSetIterator::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex>::new(this)
    }

    #[inline]
    pub unsafe fn end(
        this: *const Self,
    ) -> IntrusiveSetEndIterator<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> {
        IntrusiveSetEndIterator::<SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>, GetIntrusiveSetIndex> {
            _empty: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy> IntrusiveSet<Variable, GetActiveLoopVariablesIndex<T>> {
    #[inline]
    pub unsafe fn index(this: *const Self, x: Variable) -> *mut usize {
        &raw mut (*(*this).index_functor.call(x)).value
    }
}

impl IntrusiveSet<SnapshotTableKeyStoreObservability, GetActiveKeysIndex> {
    #[inline]
    pub unsafe fn index(this: *const Self, x: SnapshotTableKeyStoreObservability) -> *mut usize {
        &raw mut (*(*this).index_functor.call(x)).value
    }
}

pub trait Index<T, U>: Sized {
    unsafe fn index(this: *const Self, x: SnapshotTableKey<T, U, SnapshotTableEntry<T, U>>) -> *mut usize;
}

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_2 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_3 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_4 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_5 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_6 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_7 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_8 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_9 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_10 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_11 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_12 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_13 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_14 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_15 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_16 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_17 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_18 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetEndIteratorVariable_19 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetEndIteratorVariable_20 = IntrusiveSetEndIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerGraphVisitor>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_2 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        BranchEliminationReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_3 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        DeadCodeEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceDeadCodeEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetIteratorVariable_4 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<DeadCodeEliminationReducer<StackCheckLoweringReducer<GrowableStacksReducer>>>,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_5 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        DuplicationOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceDuplicationOptimizationReducer>>,
    >,
>;

pub type IntrusiveSetIteratorVariable_6 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceSimplifiedOptimizationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_7 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceValueNumberingReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_8 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        InstructionSelectionNormalizationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceInstructionSelectionNormalizationReducerGraphVisitor>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_9 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceLateLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetIteratorVariable_10 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LateLoadEliminationReducerMachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_11 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            EmitProjectionReducer<AssemblerOpInterfaceLoadStoreSimplificationReducerGraphVisitor>,
        >,
    >,
>;

pub type IntrusiveSetIteratorVariable_12 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        LoadStoreSimplificationReducer<
            InstructionSelectionNormalizationReducer<
                EmitProjectionReducer<
                    AssemblerOpInterfaceLoadStoreSimplificationReducerInstructionSelectionNormalizationReducer,
                >,
            >,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_13 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_14 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetIteratorVariable_15 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        MachineOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
        >,
    >,
>;

pub type IntrusiveSetIteratorVariable_16 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_17 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        SelectLoweringReducer<EmitProjectionReducer<AssemblerOpInterfaceSelectLoweringReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_18 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        StoreStoreEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceStoreStoreEliminationReducer>>,
    >,
>;

#[cfg(feature = "unittests")]
pub type IntrusiveSetIteratorVariable_19 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoadEliminationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoadEliminationReducerGraphVisitor>>,
    >,
>;

pub type IntrusiveSetIteratorVariable_20 = IntrusiveSetIterator<
    Variable,
    GetActiveLoopVariablesIndex<
        WasmLoweringReducer<
            MachineOptimizationReducer<
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            >,
        >,
    >,
>;

impl<T: Copy> Index<OpIndex, VariableData> for IntrusiveSet<Variable, GetActiveLoopVariablesIndex<T>> {
    #[inline(always)]
    unsafe fn index(this: *const Self, x: Variable) -> *mut usize {
        IntrusiveSet::<Variable, GetActiveLoopVariablesIndex<T>>::index(this, x)
    }
}

rt::forward!(IntrusiveSet<SnapshotTableKeyStoreObservability, GetActiveKeysIndex> as Index<StoreObservability, MaybeRedundantStoresKeyData>: index(this: *const Self, x: SnapshotTableKeyStoreObservability) -> *mut usize = IntrusiveSet::<SnapshotTableKeyStoreObservability, GetActiveKeysIndex>::index);
